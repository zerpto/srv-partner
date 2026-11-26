use axum::extract::State;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::resource::RESOURCE;
use crate::http::v1::{controllers::partners, requests::partners::LookupQuery};

/// `GET /v1/partner/customers/lookup`: who already uses a tax ID or a code.
///
/// # Errors
///
/// `403` without the permission to see customers, `400` when neither `tax_id` nor `code` is sent.
#[debug_handler]
pub async fn lookup(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Query(query): Query<LookupQuery>,
) -> ApiResult {
    partners::lookup(RESOURCE, &ctx, &session, query).await
}
