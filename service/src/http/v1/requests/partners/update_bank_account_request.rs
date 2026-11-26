use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;

use super::check_required_text::check_required_text;
use crate::models::partner_bank_accounts::BankAccountChanges;

/// `PATCH .../{id}/bank-accounts/{bank_account_id}`
/// (`VendorBankAccountUpdate`): only the fields sent change.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct UpdateBankAccountRequest {
    #[validate(custom(function = "check_required_text"))]
    #[serde(default)]
    pub bank_name: Option<String>,
    #[validate(custom(function = "check_required_text"))]
    #[serde(default)]
    pub account_number: Option<String>,
    #[validate(custom(function = "check_required_text"))]
    #[serde(default)]
    pub account_holder: Option<String>,
    #[serde(default)]
    pub primary: Option<bool>,
}

impl UpdateBankAccountRequest {
    /// Trims the checked body.
    #[must_use]
    pub fn into_domain(self) -> BankAccountChanges {
        let trim = |text: String| text.trim().to_string();
        BankAccountChanges {
            bank_name: self.bank_name.map(trim),
            account_number: self.account_number.map(trim),
            account_holder: self.account_holder.map(trim),
            primary: self.primary,
        }
    }
}
