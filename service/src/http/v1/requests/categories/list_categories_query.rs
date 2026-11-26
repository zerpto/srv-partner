use serde::Deserialize;
use zerpto_core::http::problem::Problem;

use crate::models::business_partners::PartnerKind;

/// The query of `GET /v1/partner/categories`, besides paging.
#[derive(Debug, Default, Deserialize)]
pub struct ListCategoriesQuery {
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub q: Option<String>,
}

impl ListCategoriesQuery {
    /// The kind to list, when one is asked for.
    ///
    /// # Errors
    ///
    /// `400` for a `type` that is neither kind.
    pub fn kind(&self) -> Result<Option<PartnerKind>, Problem> {
        self.kind
            .as_deref()
            .map(|kind| {
                PartnerKind::parse(kind).ok_or_else(|| {
                    Problem::bad_request("invalid_type", "`type` must be `customer` or `vendor`.")
                        .field("type")
                })
            })
            .transpose()
    }
}
