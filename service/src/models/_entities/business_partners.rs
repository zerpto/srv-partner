//! `SeaORM` entity for the `business_partners` table.

use sea_orm::entity::prelude::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, DeriveEntityModel, Serialize, Deserialize)]
#[sea_orm(table_name = "business_partners")]
pub struct Model {
    pub created_at: DateTimeWithTimeZone,
    pub updated_at: DateTimeWithTimeZone,
    #[sea_orm(primary_key, auto_increment = false)]
    pub id: Uuid,
    #[sea_orm(unique_key = "idx_business_partners_tenant_id_kind_code")]
    pub tenant_id: Uuid,
    #[sea_orm(unique_key = "idx_business_partners_tenant_id_kind_code")]
    pub kind: String,
    #[sea_orm(unique_key = "idx_business_partners_tenant_id_kind_code")]
    pub code: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub tax_id: Option<String>,
    pub payment_terms_days: i32,
    pub status: String,
    pub region_id: Option<Uuid>,
    pub line1: Option<String>,
    pub line2: Option<String>,
    pub country: Option<String>,
    pub province: Option<String>,
    pub district: Option<String>,
    pub sub_district: Option<String>,
    pub village: Option<String>,
    pub postal_code: Option<String>,
    pub category_id: Option<Uuid>,
    pub website: Option<String>,
    pub vat_registered: bool,
    #[sea_orm(column_type = "Text", nullable)]
    pub notes: Option<String>,
    #[sea_orm(column_type = "Decimal(Some((18, 2)))", nullable)]
    pub credit_limit: Option<Decimal>,
    pub salesperson_id: Option<Uuid>,
    pub nib: Option<String>,
    pub delivery_terms: Option<String>,
    pub lead_time_days: Option<i32>,
    pub withholding_tax_rate_id: Option<Uuid>,
    pub default_expense_account_id: Option<Uuid>,
    pub default_payable_account_id: Option<Uuid>,
    pub created_by: Option<Uuid>,
    pub updated_by: Option<Uuid>,
}

#[derive(Copy, Clone, Debug, EnumIter, DeriveRelation)]
pub enum Relation {}
