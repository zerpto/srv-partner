use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Ported from the monolith's `business_partners`: customers and vendors are the same record, told
/// apart by `kind` (`customer` or `vendor`).
///
/// `tenant_id` (IAM) and `region_id` (reference-data) are other services' records, so they are
/// plain UUIDs without foreign keys.
///
/// Written by hand (no generator can run here); it matches what
/// `cargo loco generate model` would write for these columns.
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "business_partners",
            &[
                ("id", ColType::PkUuid),
                ("tenant_id", ColType::Uuid),
                // `customer` or `vendor`: both have the same fields.
                ("kind", ColType::String),
                ("code", ColType::String),
                ("name", ColType::String),
                ("email", ColType::StringNull),
                ("phone", ColType::StringNull),
                ("tax_id", ColType::StringNull),
                ("payment_terms_days", ColType::Integer),
                ("status", ColType::String),
                ("region_id", ColType::UuidNull),
                ("line1", ColType::StringNull),
                ("line2", ColType::StringNull),
                ("country", ColType::StringNull),
                ("province", ColType::StringNull),
                ("district", ColType::StringNull),
                ("sub_district", ColType::StringNull),
                ("village", ColType::StringNull),
                ("postal_code", ColType::StringNull),
            ],
            &[],
        )
        .await?;
        // A code is unique among a tenant's customers, and among its vendors
        // (a customer and a vendor may share one).
        m.create_index(
            Index::create()
                .name("idx_business_partners_tenant_id_kind_code")
                .table(Alias::new("business_partners"))
                .col(Alias::new("tenant_id"))
                .col(Alias::new("kind"))
                .col(Alias::new("code"))
                .unique()
                .to_owned(),
        )
        .await
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "business_partners").await
    }
}
