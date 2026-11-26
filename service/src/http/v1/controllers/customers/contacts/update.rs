use axum::extract::State;
use loco_rs::prelude::*;
use zerpto_core::{
    http::{problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::super::resource::RESOURCE;
use crate::http::v1::{controllers::partners::contacts, requests::partners::UpdateContactRequest};

/// `PATCH /v1/partner/customers/{id}/contacts/{contact_id}`
///
/// # Errors
///
/// `403` without the permission to manage customers, `404` when the tenant has no
/// such customer or contact, `422` for invalid input.
#[debug_handler]
pub async fn update(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path((id, contact_id)): Path<(String, String)>,
    ValidatedJson(body): ValidatedJson<UpdateContactRequest>,
) -> ApiResult {
    contacts::update(RESOURCE, &ctx, &session, &id, &contact_id, body).await
}
