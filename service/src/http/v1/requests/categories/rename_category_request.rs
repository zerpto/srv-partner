use serde::{Deserialize, Serialize};
use ts_rs::TS;
use validator::Validate;

use super::check_category_name::check_category_name;

/// `PATCH /v1/partner/categories/{id}` (`PartnerCategoryUpdate`). A `type` in
/// the body is ignored: a category's type is fixed.
#[derive(Debug, Deserialize, Serialize, Validate, TS)]
pub struct RenameCategoryRequest {
    #[validate(custom(function = "check_category_name"))]
    pub name: String,
}

impl RenameCategoryRequest {
    /// The trimmed name of the checked body.
    #[must_use]
    pub fn into_domain(self) -> String {
        self.name.trim().to_string()
    }
}
