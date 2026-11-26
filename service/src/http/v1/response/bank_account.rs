use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::ids::ApiIds;

use crate::{http::ids::BANK_ACCOUNT, models::partner_bank_accounts::Model};

/// A bank account the tenant pays a vendor into (`VendorBankAccount`).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct VendorBankAccount {
    pub id: String,
    pub bank_name: String,
    pub account_number: String,
    pub account_holder: String,
    pub primary: bool,
}

impl From<&Model> for VendorBankAccount {
    fn from(account: &Model) -> Self {
        Self {
            id: ApiIds::new(BANK_ACCOUNT).encode(&account.id),
            bank_name: account.bank_name.clone(),
            account_number: account.account_number.clone(),
            account_holder: account.account_holder.clone(),
            primary: account.is_primary,
        }
    }
}
