use axum::{extract::State, http::Uri};
use loco_rs::prelude::*;
use zerpto_core::http::{paging::Paging, problem::ApiResult, session::CurrentSession};

use super::super::resource::RESOURCE;
use crate::http::v1::controllers::partners::contacts;

/// `GET /v1/partner/customers/{id}/contacts`
///
/// # Errors
///
/// `403` without the permission to see customers, `404` when the tenant has no such
/// customer, `400` for a bad page.
#[debug_handler]
pub async fn list(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    uri: Uri,
    Path(id): Path<String>,
    Query(paging): Query<Paging>,
) -> ApiResult {
    contacts::list(RESOURCE, &ctx, &session, &uri, &id, &paging).await
}
