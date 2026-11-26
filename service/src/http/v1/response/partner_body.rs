use serde::{Deserialize, Serialize};
use ts_rs::TS;

use super::{customer::Customer, vendor::Vendor};
use crate::models::business_partners::{PartnerDetails, PartnerKind};

/// A partner as its own resource shows it: the handlers of both kinds are
/// shared, so they render either one.
#[derive(Debug, Serialize, Deserialize, TS)]
#[serde(untagged)]
pub enum PartnerBody {
    Customer(Box<Customer>),
    Vendor(Box<Vendor>),
}

impl From<&PartnerDetails> for PartnerBody {
    fn from(details: &PartnerDetails) -> Self {
        match PartnerKind::parse(&details.partner.kind) {
            Some(PartnerKind::Vendor) => Self::Vendor(Box::new(Vendor::from(details))),
            _ => Self::Customer(Box::new(Customer::from(details))),
        }
    }
}
