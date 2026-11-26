use axum::extract::State;
use loco_rs::prelude::*;
use zerpto_core::{
    http::{problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::resource::RESOURCE;
use crate::http::v1::{controllers::partners, requests::partners::UpdatePartnerRequest};

/// `PATCH /v1/partner/customers/{id}`: change only the fields sent.
///
/// # Errors
///
/// `403` without the permission to manage customers, `404` when the tenant has no
/// such customer, `409` for a taken code, `422` for invalid input or a refused
/// address, `503` when the permission or the address cannot be checked.
#[debug_handler]
pub async fn update(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    ValidatedJson(body): ValidatedJson<UpdatePartnerRequest>,
) -> ApiResult {
    partners::update(RESOURCE, &ctx, &session, &id, body).await
}
