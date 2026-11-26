use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::{helpers::format_amount, http::ids::ApiIds};

use super::{address::Address, contact::PartnerContact};
use crate::{
    http::ids::{CATEGORY, USER},
    models::business_partners::{PartnerDetails, PartnerKind},
};

/// What customers and vendors share (`BusinessPartner` in the API contract).
/// The id starts with `cus-` on customers and `vnd-` on vendors.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct BusinessPartner {
    pub id: String,
    pub code: String,
    pub name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    /// NPWP.
    pub tax_id: Option<String>,
    /// Left out until an address has been set.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[ts(optional)]
    pub address: Option<Address>,
    pub payment_terms_days: i32,
    pub category_id: Option<String>,
    pub category_name: Option<String>,
    pub website: Option<String>,
    pub vat_registered: bool,
    /// Logos are not served yet: always `null`.
    pub logo_url: Option<String>,
    pub notes: Option<String>,
    /// Decimal string in the base currency; `null` is no limit.
    pub credit_limit: Option<String>,
    /// The primary one first, then by name.
    pub contacts: Vec<PartnerContact>,
    pub status: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    /// The user (`usr-`) who created it; `null` for an API key and for records made before this
    /// was kept.
    pub created_by: Option<String>,
    /// The user (`usr-`) who last changed it (fields, contacts, bank accounts, archive or
    /// restore); `null` as above.
    pub updated_by: Option<String>,
}

impl From<&PartnerDetails> for BusinessPartner {
    fn from(details: &PartnerDetails) -> Self {
        let partner = &details.partner;
        let kind = PartnerKind::parse(&partner.kind).unwrap_or(PartnerKind::Customer);
        Self {
            id: ApiIds::new(kind.id_prefix()).encode(&partner.id),
            code: partner.code.clone(),
            name: partner.name.clone(),
            email: partner.email.clone(),
            phone: partner.phone.clone(),
            tax_id: partner.tax_id.clone(),
            address: partner.address().map(Address::from),
            payment_terms_days: partner.payment_terms_days,
            category_id: partner
                .category_id
                .map(|id| ApiIds::new(CATEGORY).encode(&id)),
            category_name: details.category_name.clone(),
            website: partner.website.clone(),
            vat_registered: partner.vat_registered,
            logo_url: None,
            notes: partner.notes.clone(),
            credit_limit: partner.credit_limit.as_ref().map(format_amount),
            contacts: details.contacts.iter().map(PartnerContact::from).collect(),
            status: partner.status.clone(),
            created_at: partner.created_at.with_timezone(&Utc),
            updated_at: partner.updated_at.with_timezone(&Utc),
            created_by: partner.created_by.map(|id| ApiIds::new(USER).encode(&id)),
            updated_by: partner.updated_by.map(|id| ApiIds::new(USER).encode(&id)),
        }
    }
}
