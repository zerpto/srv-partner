use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::ids::ApiIds;

use crate::{http::ids::CONTACT, models::partner_contacts::Model};

/// A person to reach at a customer or vendor (`PartnerContact`).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct PartnerContact {
    pub id: String,
    pub name: String,
    pub role: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub primary: bool,
}

impl From<&Model> for PartnerContact {
    fn from(contact: &Model) -> Self {
        Self {
            id: ApiIds::new(CONTACT).encode(&contact.id),
            name: contact.name.clone(),
            role: contact.role.clone(),
            email: contact.email.clone(),
            phone: contact.phone.clone(),
            primary: contact.is_primary,
        }
    }
}
