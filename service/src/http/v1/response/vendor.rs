use serde::{Deserialize, Serialize};
use ts_rs::TS;
use uuid::Uuid;
use zerpto_core::http::ids::ApiIds;

use super::{bank_account::VendorBankAccount, partner::BusinessPartner};
use crate::{
    http::ids::{ACCOUNT, TAX_RATE},
    models::business_partners::PartnerDetails,
};

/// A vendor (`Vendor` in the API contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Vendor {
    #[serde(flatten)]
    pub partner: BusinessPartner,
    pub nib: Option<String>,
    pub delivery_terms: Option<String>,
    pub lead_time_days: Option<i32>,
    pub withholding_tax_rate_id: Option<String>,
    pub default_expense_account_id: Option<String>,
    pub default_payable_account_id: Option<String>,
    pub bank_accounts: Vec<VendorBankAccount>,
}

impl From<&PartnerDetails> for Vendor {
    fn from(details: &PartnerDetails) -> Self {
        let partner = &details.partner;
        let account = |id: Uuid| ApiIds::new(ACCOUNT).encode(&id);
        Self {
            partner: BusinessPartner::from(details),
            nib: partner.nib.clone(),
            delivery_terms: partner.delivery_terms.clone(),
            lead_time_days: partner.lead_time_days,
            withholding_tax_rate_id: partner
                .withholding_tax_rate_id
                .map(|id| ApiIds::new(TAX_RATE).encode(&id)),
            default_expense_account_id: partner.default_expense_account_id.map(account),
            default_payable_account_id: partner.default_payable_account_id.map(account),
            bank_accounts: details
                .bank_accounts
                .iter()
                .map(VendorBankAccount::from)
                .collect(),
        }
    }
}
