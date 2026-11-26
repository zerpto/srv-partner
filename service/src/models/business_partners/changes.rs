use sea_orm::prelude::Decimal;
use uuid::Uuid;
use zerpto_core::http::nullable::Nullable;

use crate::models::address::Address;

/// A change to a business partner.
///
/// Only what is present changes; `Nullable::Null` clears a value, and a new address replaces the
/// whole old one.
///
/// Status is not here: it changes by archiving and restoring only. Contacts and bank accounts have
/// calls of their own.
#[derive(Debug, Default)]
pub struct PartnerChanges {
    pub code: Option<String>,
    pub name: Option<String>,
    pub email: Nullable<String>,
    pub phone: Nullable<String>,
    pub tax_id: Nullable<String>,
    pub address: Option<Address>,
    pub payment_terms_days: Option<i32>,
    pub category_id: Nullable<Uuid>,
    pub website: Nullable<String>,
    pub vat_registered: Option<bool>,
    pub notes: Nullable<String>,
    pub credit_limit: Nullable<Decimal>,
    pub salesperson_id: Nullable<Uuid>,
    pub nib: Nullable<String>,
    pub delivery_terms: Nullable<String>,
    pub lead_time_days: Nullable<i32>,
    pub withholding_tax_rate_id: Nullable<Uuid>,
    pub default_expense_account_id: Nullable<Uuid>,
    pub default_payable_account_id: Nullable<Uuid>,
    /// The user who makes the change; `None` when no user does. Fills `updated_by`.
    pub actor_id: Option<Uuid>,
}
