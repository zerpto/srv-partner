use super::Model;
use crate::models::{partner_bank_accounts, partner_contacts};

/// A business partner with what the API shows beside its columns.
#[derive(Debug)]
pub struct PartnerDetails {
    pub partner: Model,
    pub category_name: Option<String>,
    /// The primary one first, then by name.
    pub contacts: Vec<partner_contacts::Model>,
    /// The primary one first, then by bank name; empty for a customer.
    pub bank_accounts: Vec<partner_bank_accounts::Model>,
}
