use axum::extract::State;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::super::resource::RESOURCE;
use crate::http::v1::controllers::partners::contacts;

/// `DELETE /v1/partner/customers/{id}/contacts/{contact_id}` (`204`)
///
/// # Errors
///
/// `403` without the permission to manage customers, `404` when the tenant has no
/// such customer or contact.
#[debug_handler]
pub async fn delete(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path((id, contact_id)): Path<(String, String)>,
) -> ApiResult {
    contacts::delete(RESOURCE, &ctx, &session, &id, &contact_id).await
}
