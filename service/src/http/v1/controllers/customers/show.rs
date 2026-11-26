use axum::extract::State;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::resource::RESOURCE;
use crate::http::v1::controllers::partners;

/// `GET /v1/partner/customers/{id}`
///
/// # Errors
///
/// `403` without the permission to see customers, `404` when the tenant has no such
/// customer.
#[debug_handler]
pub async fn show(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    partners::show(RESOURCE, &ctx, &session, &id).await
}
