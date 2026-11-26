use axum::extract::State;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::resource::RESOURCE;
use crate::http::v1::controllers::partners;

/// `DELETE /v1/partner/customers/{id}`: archive the customer (`204`). Customers are never
/// deleted, because their documents keep pointing to them.
///
/// # Errors
///
/// `403` without the permission to manage customers, `404` when the tenant has no
/// such customer, `409` when it has open invoices, `503` when
/// the permission or the open documents cannot be checked.
#[debug_handler]
pub async fn archive(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    partners::archive(RESOURCE, &ctx, &session, &id).await
}
