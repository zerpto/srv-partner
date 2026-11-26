use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::ids::ApiIds;

use super::partner::BusinessPartner;
use crate::{http::ids::USER, models::business_partners::PartnerDetails};

/// A customer (`Customer` in the API contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct Customer {
    #[serde(flatten)]
    pub partner: BusinessPartner,
    pub salesperson_id: Option<String>,
}

impl From<&PartnerDetails> for Customer {
    fn from(details: &PartnerDetails) -> Self {
        Self {
            partner: BusinessPartner::from(details),
            salesperson_id: details
                .partner
                .salesperson_id
                .map(|id| ApiIds::new(USER).encode(&id)),
        }
    }
}
