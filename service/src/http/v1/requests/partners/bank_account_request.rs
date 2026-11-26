use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;

use super::check_required_text::check_required_text;
use crate::models::partner_bank_accounts::BankAccountInput;

/// A bank account to add (`VendorBankAccountInput`): an entry of
/// `bank_accounts` on a new vendor, or the body of
/// `POST .../{id}/bank-accounts`.
#[derive(Debug, Clone, Deserialize, Serialize, Validate, TS)]
pub struct BankAccountRequest {
    #[validate(custom(function = "check_required_text"))]
    pub bank_name: String,
    #[validate(custom(function = "check_required_text"))]
    pub account_number: String,
    #[validate(custom(function = "check_required_text"))]
    pub account_holder: String,
    #[serde(default)]
    pub primary: bool,
}

impl BankAccountRequest {
    /// Trims the checked entry.
    #[must_use]
    pub fn into_domain(self) -> BankAccountInput {
        BankAccountInput {
            bank_name: self.bank_name.trim().to_string(),
            account_number: self.account_number.trim().to_string(),
            account_holder: self.account_holder.trim().to_string(),
            primary: self.primary,
        }
    }
}
