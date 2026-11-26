use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;

use super::{check_category_name::check_category_name, check_category_type::check_category_type};
use crate::models::business_partners::PartnerKind;

/// `POST /v1/partner/categories` (`PartnerCategoryInput`).
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct CreateCategoryRequest {
    #[validate(custom(function = "check_category_type"))]
    #[serde(rename = "type")]
    pub kind: String,
    #[validate(custom(function = "check_category_name"))]
    pub name: String,
}

impl CreateCategoryRequest {
    /// The kind and the trimmed name of the checked body.
    #[must_use]
    pub fn into_domain(self) -> (PartnerKind, String) {
        (
            PartnerKind::parse(&self.kind).unwrap_or(PartnerKind::Customer),
            self.name.trim().to_string(),
        )
    }
}
