use std::collections::BTreeSet;

use async_trait::async_trait;
use loco_rs::{
    prelude::*,
    task::{Task, TaskInfo, Vars},
};

use crate::models::{
    _entities::{business_partners, partner_categories},
    partner_categories::SeedOutcome,
};

/// Seeds the default partner categories for tenants that used partner before the seed existed.
///
/// Run `cargo loco task categories:seed tenant_id:<uuid>` or `... all:true`. IAM sends no event
/// for these tenants.
///
/// `all:true` takes every tenant with any business partner or category. Safe to run again: the
/// `partner_seeds` marker makes a tenant that was seeded before a no-op, and it never brings back
/// a deleted category. It logs how many tenants it seeded and skipped.
pub struct SeedCategories;

/// The `event_id` kept on the marker of a tenant seeded by this task.
const EVENT_ID: &str = "task:categories:seed";

#[async_trait]
impl Task for SeedCategories {
    fn task(&self) -> TaskInfo {
        TaskInfo {
            name: "categories:seed".to_string(),
            detail: "Seed the default partner categories: tenant_id:<uuid> or all:true."
                .to_string(),
        }
    }

    async fn run(&self, ctx: &AppContext, vars: &Vars) -> Result<()> {
        // A task runs without the initializers; seeding needs only the database.
        let tenants: Vec<Uuid> = if let Ok(text) = vars.cli_arg("tenant_id") {
            vec![Uuid::parse_str(text.trim())
                .map_err(|_| Error::string("tenant_id must be a plain UUID"))?]
        } else if vars.cli_arg("all").is_ok_and(|value| value == "true") {
            tenants_with_partner_data(&ctx.db).await?
        } else {
            return Err(Error::string(
                "give tenant_id:<uuid>, or all:true for every tenant with partner data",
            ));
        };

        let (mut seeded, mut skipped) = (0_u64, 0_u64);
        for tenant_id in tenants {
            match partner_categories::Model::seed_defaults(&ctx.db, tenant_id, EVENT_ID).await? {
                SeedOutcome::Seeded {
                    added,
                    skipped: kept,
                } => {
                    tracing::info!(%tenant_id, added, kept, "seeded the default categories");
                    seeded += 1;
                }
                SeedOutcome::AlreadySeeded => skipped += 1,
            }
        }
        tracing::info!(
            tenants_seeded = seeded,
            tenants_skipped = skipped,
            "category seed done"
        );
        Ok(())
    }
}

/// The distinct tenants of `business_partners` and `partner_categories`.
async fn tenants_with_partner_data(db: &DatabaseConnection) -> Result<Vec<Uuid>> {
    let from_partners: Vec<Uuid> = business_partners::Entity::find()
        .select_only()
        .column(business_partners::Column::TenantId)
        .distinct()
        .into_tuple()
        .all(db)
        .await?;
    let from_categories: Vec<Uuid> = partner_categories::Entity::find()
        .select_only()
        .column(partner_categories::Column::TenantId)
        .distinct()
        .into_tuple()
        .all(db)
        .await?;
    let tenants: BTreeSet<Uuid> = from_partners.into_iter().chain(from_categories).collect();
    Ok(tenants.into_iter().collect())
}
