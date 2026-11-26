use serde::Deserialize;
use uuid::Uuid;
use zerpto_core::http::{ids::ApiIds, problem::Problem};

use crate::models::business_partners::PartnerKind;

/// What `GET /v1/partner/customers/lookup` and `GET /v1/partner/vendors/lookup` ask.
#[derive(Debug, Default, Deserialize)]
pub struct LookupQuery {
    pub tax_id: Option<String>,
    pub code: Option<String>,
    /// A partner to leave out, so an edit form does not meet itself.
    pub exclude_id: Option<String>,
}

/// The values of a [`LookupQuery`], trimmed and checked.
#[derive(Debug)]
pub struct Lookup {
    pub tax_id: Option<String>,
    pub code: Option<String>,
    pub exclude_id: Option<Uuid>,
}

fn non_blank(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

impl LookupQuery {
    /// The lookup to run for a partner of `kind`.
    ///
    /// # Errors
    ///
    /// `400` when neither `tax_id` nor `code` is given, or `exclude_id` is not an id of `kind`.
    pub fn into_domain(self, kind: PartnerKind) -> Result<Lookup, Problem> {
        let tax_id = non_blank(self.tax_id);
        let code = non_blank(self.code);
        if tax_id.is_none() && code.is_none() {
            return Err(
                Problem::bad_request("lookup_value_required", "Send `tax_id` or `code`.")
                    .field("tax_id"),
            );
        }
        let exclude_id = self
            .exclude_id
            .as_deref()
            .map(|id| {
                ApiIds::new(kind.id_prefix()).parse(id).ok_or_else(|| {
                    Problem::bad_request(
                        "invalid_exclude_id",
                        format!("`exclude_id` must be a `{}-` id.", kind.id_prefix()),
                    )
                    .field("exclude_id")
                })
            })
            .transpose()?;
        Ok(Lookup {
            tax_id,
            code,
            exclude_id,
        })
    }
}
