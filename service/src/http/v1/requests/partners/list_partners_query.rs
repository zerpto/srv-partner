use serde::Deserialize;
use uuid::Uuid;
use zerpto_core::http::{filters::QueryParam, ids::ApiIds, problem::Problem};

use crate::{
    http::ids::{CATEGORY, USER},
    models::business_partners::{Filter, PartnerKind, PartnerStatus, Sort},
};

/// The id of an id filter, or `400`.
fn id_filter(
    value: Option<&str>,
    prefix: &str,
    code: &'static str,
    field: &'static str,
) -> Result<Option<Uuid>, Problem> {
    value
        .map(|id| {
            ApiIds::new(prefix).parse(id).ok_or_else(|| {
                Problem::bad_request(code, format!("`{field}` must be a `{prefix}-` id."))
                    .field(field)
            })
        })
        .transpose()
}

/// The query of `GET /v1/partner/customers` and `GET /v1/partner/vendors`,
/// besides paging.
#[derive(Debug, Default, Deserialize)]
pub struct ListPartnersQuery {
    pub status: Option<String>,
    pub q: Option<String>,
    pub sort: Option<String>,
    pub created_after: Option<String>,
    pub created_before: Option<String>,
    pub category_id: Option<String>,
    /// Customers only; ignored for vendors.
    pub salesperson_id: Option<String>,
}

impl ListPartnersQuery {
    /// What to list of `kind`, and in which order.
    ///
    /// # Errors
    ///
    /// `400` for a filter or sort order that cannot be read.
    pub fn into_domain(self, kind: PartnerKind) -> Result<(Filter, Sort), Problem> {
        let sort = self.sort.as_deref().map_or_else(
            || Ok(Sort::default()),
            |value| {
                Sort::parse(value).ok_or_else(|| {
                    Problem::bad_request(
                        "invalid_sort",
                        "`sort` must be `code`, `name` or `created_at`, with `-` in front for descending.",
                    )
                    .field("sort")
                })
            },
        )?;
        let status = self
            .status
            .map(|status| {
                PartnerStatus::parse(&status).ok_or_else(|| {
                    Problem::bad_request(
                        "invalid_status",
                        "`status` must be `active` or `archived`.",
                    )
                    .field("status")
                })
            })
            .transpose()?;
        let category_id = id_filter(
            self.category_id.as_deref(),
            CATEGORY,
            "invalid_category_id",
            "category_id",
        )?;
        let salesperson_id = match kind {
            PartnerKind::Customer => id_filter(
                self.salesperson_id.as_deref(),
                USER,
                "invalid_salesperson_id",
                "salesperson_id",
            )?,
            PartnerKind::Vendor => None,
        };
        let filter = Filter {
            category_id,
            salesperson_id,
            status,
            q: self.q,
            created_after: QueryParam::new(
                self.created_after.as_deref(),
                "created_after",
                "invalid_created_after",
            )
            .timestamp()?,
            created_before: QueryParam::new(
                self.created_before.as_deref(),
                "created_before",
                "invalid_created_before",
            )
            .timestamp()?,
        };
        Ok((filter, sort))
    }
}
