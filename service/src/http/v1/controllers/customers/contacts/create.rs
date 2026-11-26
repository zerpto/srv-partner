use axum::{extract::State, http::HeaderMap};
use loco_rs::prelude::*;
use zerpto_core::{
    http::{problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::super::resource::RESOURCE;
use crate::http::v1::{controllers::partners::contacts, requests::partners::ContactRequest};

/// `POST /v1/partner/customers/{id}/contacts`
///
/// # Errors
///
/// `403` without the permission to manage customers, `404` when the tenant has no
/// such customer, `422` for invalid input or one contact too many.
#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
    ValidatedJson(body): ValidatedJson<ContactRequest>,
) -> ApiResult {
    contacts::create(RESOURCE, &ctx, &session, &headers, &id, body).await
}
