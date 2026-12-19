//! Giving a tenant the default partner categories.

use loco_rs::prelude::*;
use sea_orm::SqlErr;

use super::SeedOutcome;
use crate::{
    data::DEFAULT_CATEGORIES,
    models::{
        _entities::partner_categories::{ActiveModel, Model},
        partner_seeds,
    },
};

impl Model {
    /// Inserts the default categories (`data::DEFAULT_CATEGORIES`) for the tenant, in ONE
    /// transaction together with the tenant's `categories` marker (`partner_seeds`).
    ///
    /// Safe to repeat and to run concurrently: the marker's unique `(tenant_id, name)` lets
    /// exactly one call win, and the others get `AlreadySeeded` without touching the categories,
    /// even when the tenant deleted every seeded category since. A category the tenant already
    /// has (same kind and name, ignoring case) is skipped and the rest is added. `event_id` is the
    /// IAM event (or the task) that asked for it, kept on the marker.
    ///
    /// # Errors
    ///
    /// When a query fails (the transaction is then rolled back, marker included, so a retry
    /// starts clean).
    pub async fn seed_defaults(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        event_id: &str,
    ) -> ModelResult<SeedOutcome> {
        if partner_seeds::Model::exists_for_tenant(db, tenant_id, partner_seeds::CATEGORIES).await?
        {
            return Ok(SeedOutcome::AlreadySeeded);
        }

        let txn = db.begin().await?;
        // The marker goes in first: a concurrent seed for the same tenant waits here for this
        // transaction and then loses on the unique index.
        let marker = partner_seeds::ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            name: ActiveValue::set(partner_seeds::CATEGORIES.to_string()),
            event_id: ActiveValue::set(event_id.to_string()),
            ..Default::default()
        }
        .insert(&txn)
        .await;
        match marker {
            Ok(_) => {}
            Err(err) if matches!(err.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => {
                txn.rollback().await?;
                return Ok(SeedOutcome::AlreadySeeded);
            }
            Err(err) => return Err(err.into()),
        }

        let (mut added, mut skipped) = (0, 0);
        for (kind, name) in DEFAULT_CATEGORIES {
            let name = name.trim();
            if Self::name_taken(&txn, tenant_id, kind, name, None).await? {
                skipped += 1;
                continue;
            }
            ActiveModel {
                tenant_id: ActiveValue::set(tenant_id),
                kind: ActiveValue::set(kind.as_str().to_string()),
                name: ActiveValue::set(name.to_string()),
                ..Default::default()
            }
            .insert(&txn)
            .await?;
            added += 1;
        }
        txn.commit().await?;
        Ok(SeedOutcome::Seeded { added, skipped })
    }
}
