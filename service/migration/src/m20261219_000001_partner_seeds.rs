use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// One row per tenant and kind of default data that was seeded (today only `categories`).
///
/// It is written in the same transaction as the seeded rows, and its unique `(tenant_id, name)`
/// makes a replayed or concurrent `extension.enabled` event a no-op, even after the tenant deleted
/// the seeded categories. `tenant_id` is IAM's record: a plain UUID. `event_id` is the IAM event
/// (or the task) that seeded it.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "partner_seeds",
            &[
                ("id", ColType::PkUuid),
                ("tenant_id", ColType::Uuid),
                ("name", ColType::String),
                ("event_id", ColType::String),
            ],
            &[],
        )
        .await?;
        m.create_index(
            Index::create()
                .name("idx_partner_seeds_tenant_id_name")
                .table(Alias::new("partner_seeds"))
                .col(Alias::new("tenant_id"))
                .col(Alias::new("name"))
                .unique()
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "partner_seeds").await
    }
}
