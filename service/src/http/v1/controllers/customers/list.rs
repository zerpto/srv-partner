use axum::{extract::State, http::Uri};
use loco_rs::prelude::*;
use zerpto_core::http::{paging::Paging, problem::ApiResult, session::CurrentSession};

use super::resource::RESOURCE;
use crate::http::v1::{controllers::partners, requests::partners::ListPartnersQuery};

/// `GET /v1/partner/customers`: the customers by code, archived ones included unless filtered out.
///
/// # Errors
///
/// `403` without the permission to see customers, `400` for a bad filter or page.
#[debug_handler]
pub async fn list(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    uri: Uri,
    Query(query): Query<ListPartnersQuery>,
    Query(paging): Query<Paging>,
) -> ApiResult {
    partners::list(RESOURCE, &ctx, &session, &uri, query, &paging).await
}
