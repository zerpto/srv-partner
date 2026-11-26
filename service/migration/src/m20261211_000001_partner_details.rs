use loco_rs::schema::*;
use sea_orm_migration::{prelude::*, sea_orm::ConnectionTrait};

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Columns added to `business_partners`.
///
/// `salesperson_id` (IAM), `withholding_tax_rate_id` (tax) and the default accounts (accounting)
/// are other services' records: plain UUIDs without foreign keys.
fn partner_columns() -> Vec<(&'static str, ColType)> {
    vec![
        ("category_id", ColType::UuidNull),
        ("website", ColType::StringNull),
        ("vat_registered", ColType::BooleanWithDefault(false)),
        ("notes", ColType::TextNull),
        ("credit_limit", ColType::DecimalLenNull(18, 2)),
        ("salesperson_id", ColType::UuidNull),
        ("nib", ColType::StringNull),
        ("delivery_terms", ColType::StringNull),
        ("lead_time_days", ColType::IntegerNull),
        ("withholding_tax_rate_id", ColType::UuidNull),
        ("default_expense_account_id", ColType::UuidNull),
        ("default_payable_account_id", ColType::UuidNull),
    ]
}

/// A foreign key between two tables of this service.
async fn foreign_key(
    m: &SchemaManager<'_>,
    (table, column): (&str, &str),
    target: &str,
    on_delete: ForeignKeyAction,
) -> Result<(), DbErr> {
    m.create_foreign_key(
        ForeignKey::create()
            .name(format!("fk_{table}_{column}"))
            .from(Alias::new(table), Alias::new(column))
            .to(Alias::new(target), Alias::new("id"))
            .on_delete(on_delete)
            .to_owned(),
    )
    .await
}

async fn index(m: &SchemaManager<'_>, table: &str, column: &str) -> Result<(), DbErr> {
    m.create_index(
        Index::create()
            .name(format!("idx_{table}_{column}"))
            .table(Alias::new(table))
            .col(Alias::new(column))
            .to_owned(),
    )
    .await
}

/// Partner categories, the contacts of a partner, the bank accounts of a
/// vendor, and the new fields of a business partner.
///
/// Written by hand (no generator can run here).
#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        create_table(
            m,
            "partner_categories",
            &[
                ("id", ColType::PkUuid),
                ("tenant_id", ColType::Uuid),
                // `customer` or `vendor`, as on the partners it groups.
                ("kind", ColType::String),
                ("name", ColType::String),
            ],
            &[],
        )
        .await?;
        // A name is unique per tenant and kind, whatever its case.
        m.get_connection()
            .execute_unprepared(
                "CREATE UNIQUE INDEX idx_partner_categories_tenant_id_kind_name \
                 ON partner_categories (tenant_id, kind, lower(name))",
            )
            .await?;

        for (name, column) in partner_columns() {
            add_column(m, "business_partners", name, column).await?;
        }
        // No cascade: a category in use cannot be deleted.
        foreign_key(
            m,
            ("business_partners", "category_id"),
            "partner_categories",
            ForeignKeyAction::NoAction,
        )
        .await?;
        index(m, "business_partners", "category_id").await?;

        create_table(
            m,
            "partner_contacts",
            &[
                ("id", ColType::PkUuid),
                ("tenant_id", ColType::Uuid),
                ("business_partner_id", ColType::Uuid),
                ("name", ColType::String),
                ("role", ColType::String),
                ("email", ColType::StringNull),
                ("phone", ColType::StringNull),
                ("is_primary", ColType::Boolean),
            ],
            &[],
        )
        .await?;
        create_table(
            m,
            "partner_bank_accounts",
            &[
                ("id", ColType::PkUuid),
                ("tenant_id", ColType::Uuid),
                ("business_partner_id", ColType::Uuid),
                ("bank_name", ColType::String),
                ("account_number", ColType::String),
                ("account_holder", ColType::String),
                ("is_primary", ColType::Boolean),
            ],
            &[],
        )
        .await?;
        for table in ["partner_contacts", "partner_bank_accounts"] {
            foreign_key(
                m,
                (table, "business_partner_id"),
                "business_partners",
                ForeignKeyAction::Cascade,
            )
            .await?;
            index(m, table, "business_partner_id").await?;
            // Never more than one primary entry per partner.
            m.get_connection()
                .execute_unprepared(&format!(
                    "CREATE UNIQUE INDEX idx_{table}_primary ON {table} (business_partner_id) \
                     WHERE is_primary"
                ))
                .await?;
        }
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        drop_table(m, "partner_bank_accounts").await?;
        drop_table(m, "partner_contacts").await?;
        // Dropping the column drops its foreign key and index.
        for (name, _) in partner_columns() {
            remove_column(m, "business_partners", name).await?;
        }
        drop_table(m, "partner_categories").await
    }
}
