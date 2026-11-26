use loco_rs::schema::*;
use sea_orm_migration::prelude::*;

#[derive(DeriveMigrationName)]
pub struct Migration;

/// Who created and who last changed a business partner: IAM's user ids, plain UUIDs without a
/// foreign key. Null for rows made before this column, and for a change made without a signed-in
/// user (an API key).
const COLUMNS: [&str; 2] = ["created_by", "updated_by"];

#[async_trait::async_trait]
impl MigrationTrait for Migration {
    async fn up(&self, m: &SchemaManager) -> Result<(), DbErr> {
        for name in COLUMNS {
            add_column(m, "business_partners", name, ColType::UuidNull).await?;
        }
        Ok(())
    }

    async fn down(&self, m: &SchemaManager) -> Result<(), DbErr> {
        for name in COLUMNS {
            remove_column(m, "business_partners", name).await?;
        }
        Ok(())
    }
}
