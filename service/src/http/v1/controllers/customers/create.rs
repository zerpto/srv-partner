use axum::{extract::State, http::HeaderMap};
use loco_rs::prelude::*;
use zerpto_core::{
    http::{problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::resource::RESOURCE;
use crate::http::v1::{controllers::partners, requests::partners::CreatePartnerRequest};

/// `POST /v1/partner/customers`: add an active customer. With an `Idempotency-Key`, a retry
/// returns the same customer.
///
/// # Errors
///
/// `403` without the permission to manage customers, `409` for a taken code, `422`
/// for invalid input or a refused address, `503` when the permission or the
/// address cannot be checked.
#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<CreatePartnerRequest>,
) -> ApiResult {
    partners::create(RESOURCE, &ctx, &session, &headers, body).await
}
