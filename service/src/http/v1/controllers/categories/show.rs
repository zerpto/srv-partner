use axum::{extract::State, http::StatusCode};
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::{find::find, permissions::READ, render::render};
use crate::http::v1::controllers::caller::authorize;

/// `GET /v1/partner/categories/{id}`
///
/// # Errors
///
/// `403` without the permission to see categories, `404` when the tenant has no
/// such category.
#[debug_handler]
pub async fn show(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, READ).await?;
    let category = find(&ctx, tenant_id, &id).await?;
    Ok(render(StatusCode::OK, &category))
}
