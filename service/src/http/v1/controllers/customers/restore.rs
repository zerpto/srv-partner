use axum::extract::State;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::resource::RESOURCE;
use crate::http::v1::controllers::partners;

/// `POST /v1/partner/customers/{id}/restore`: make an archived customer active again.
///
/// # Errors
///
/// `403` without the permission to manage customers, `404` when the tenant has no
/// such customer, `409` when it is not archived, `503` when the permission cannot be
/// checked.
#[debug_handler]
pub async fn restore(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    partners::restore(RESOURCE, &ctx, &session, &id).await
}
