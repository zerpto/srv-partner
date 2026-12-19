use async_trait::async_trait;
use loco_rs::{app::AppContext, Error, Result};
use uuid::Uuid;
use zerpto_core::events::{consumer::EventHandler, envelope::EventEnvelope};

use super::extension_enabled::ExtensionEnabled;
use crate::models::partner_categories::{Model, SeedOutcome};

/// Seeds the default partner categories when a tenant activates partner.
///
/// Consumes IAM's `zerpto.iam.extension.enabled`. Idempotent per tenant (the `partner_seeds`
/// marker, see `partner_categories::Model::seed_defaults`), so the at-least-once delivery and a
/// later re-enable never seed twice and never bring back a deleted category.
pub struct ExtensionEnabledHandler;

impl ExtensionEnabledHandler {
    /// The `event_type` of the envelope.
    pub const EVENT_TYPE: &'static str = "extension.enabled";
    /// The full key (`@{owner}/{key}`) IAM gives this service's extension (`key: partner` in
    /// `manifest.yaml`, first-party owner `zerpto`).
    pub const EXTENSION_KEY: &'static str = "@zerpto/partner";
}

#[async_trait]
impl EventHandler for ExtensionEnabledHandler {
    /// `Err` only when a retry could help (the database failed). An event that is not for
    /// partner, or can never be understood, is logged and acknowledged.
    async fn handle(&self, ctx: &AppContext, event: EventEnvelope) -> Result<()> {
        if event.event_type != Self::EVENT_TYPE {
            return Ok(());
        }
        let data: ExtensionEnabled = match serde_json::from_value(event.data.clone()) {
            Ok(data) => data,
            Err(err) => {
                tracing::error!(event_id = %event.id, error = %err, "extension.enabled has a bad body");
                return Ok(());
            }
        };
        if data.extension_key != Self::EXTENSION_KEY {
            return Ok(());
        }
        let Some(tenant_id) = event
            .tenant_id
            .as_deref()
            .and_then(|text| Uuid::parse_str(text).ok())
        else {
            tracing::error!(event_id = %event.id, "extension.enabled has no valid tenant_id");
            return Ok(());
        };

        let outcome = Model::seed_defaults(&ctx.db, tenant_id, &event.id)
            .await
            .map_err(|err| {
                Error::string(&format!("seeding the categories of {tenant_id}: {err}"))
            })?;
        match outcome {
            SeedOutcome::Seeded { added, skipped } => tracing::info!(
                %tenant_id, event_id = %event.id, cause = ?data.cause, added, skipped,
                "seeded the default partner categories"
            ),
            SeedOutcome::AlreadySeeded => {
                tracing::info!(%tenant_id, event_id = %event.id, "categories already seeded");
            }
        }
        Ok(())
    }
}
