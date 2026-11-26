use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::ids::ApiIds;

use crate::models::business_partners::{Model, PartnerKind};

/// The partner that already uses a tax ID or a code (`PartnerLookupHit` in the API contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct PartnerLookupHit {
    pub id: String,
    pub code: String,
    pub name: String,
    pub status: String,
}

impl From<&Model> for PartnerLookupHit {
    fn from(partner: &Model) -> Self {
        let kind = PartnerKind::parse(&partner.kind).unwrap_or(PartnerKind::Customer);
        Self {
            id: ApiIds::new(kind.id_prefix()).encode(&partner.id),
            code: partner.code.clone(),
            name: partner.name.clone(),
            status: partner.status.clone(),
        }
    }
}

/// The answer of `GET /v1/partner/{kind}/lookup` (`PartnerLookup` in the API contract): each
/// field is `null` when the value was not asked or nobody uses it.
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct PartnerLookup {
    pub tax_id: Option<PartnerLookupHit>,
    pub code: Option<PartnerLookupHit>,
}
