use sea_orm::prelude::Decimal;
use uuid::Uuid;

use crate::models::{
    address::Address, partner_bank_accounts::BankAccountInput, partner_contacts::ContactInput,
};

/// A business partner to add: the input already checked for shape, and the address already checked
/// by reference-data.
///
/// `salesperson_id` is for customers; `nib` and what follows it are for vendors.
#[derive(Debug, Default)]
pub struct NewPartner {
    pub code: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub tax_id: Option<String>,
    pub address: Option<Address>,
    pub payment_terms_days: i32,
    pub category_id: Option<Uuid>,
    pub website: Option<String>,
    pub vat_registered: bool,
    pub notes: Option<String>,
    pub credit_limit: Option<Decimal>,
    pub contacts: Vec<ContactInput>,
    pub salesperson_id: Option<Uuid>,
    pub nib: Option<String>,
    pub delivery_terms: Option<String>,
    pub lead_time_days: Option<i32>,
    pub withholding_tax_rate_id: Option<Uuid>,
    pub default_expense_account_id: Option<Uuid>,
    pub default_payable_account_id: Option<Uuid>,
    pub bank_accounts: Vec<BankAccountInput>,
    /// The user who adds it; `None` when no user does (an API key). Fills `created_by` and
    /// `updated_by`.
    pub actor_id: Option<Uuid>,
}
