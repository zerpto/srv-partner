use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use zerpto_core::http::ids::ApiIds;

use crate::{http::ids::CATEGORY, models::partner_categories::Model};

/// A partner category (`PartnerCategory` in the API contract).
#[derive(Debug, Serialize, Deserialize, TS)]
pub struct PartnerCategory {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub name: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<&Model> for PartnerCategory {
    fn from(category: &Model) -> Self {
        Self {
            id: ApiIds::new(CATEGORY).encode(&category.id),
            kind: category.kind.clone(),
            name: category.name.clone(),
            created_at: category.created_at.with_timezone(&Utc),
            updated_at: category.updated_at.with_timezone(&Utc),
        }
    }
}
