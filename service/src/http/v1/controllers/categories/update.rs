use axum::{extract::State, http::StatusCode};
use loco_rs::prelude::*;
use zerpto_core::{
    http::{problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::{find::find, permissions::MANAGE, problem::category_problem, render::render};
use crate::http::v1::{
    controllers::caller::authorize, requests::categories::RenameCategoryRequest,
};

/// `PATCH /v1/partner/categories/{id}`: rename it.
///
/// # Errors
///
/// `403` without the permission to manage categories, `404` when the tenant has
/// no such category, `409` for a taken name, `422` for invalid input.
#[debug_handler]
pub async fn update(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
    ValidatedJson(body): ValidatedJson<RenameCategoryRequest>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, MANAGE).await?;
    let category = find(&ctx, tenant_id, &id)
        .await?
        .rename(&ctx.db, body.into_domain())
        .await?
        .map_err(|err| category_problem(&err))?;
    Ok(render(StatusCode::OK, &category))
}
