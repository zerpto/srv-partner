use axum::{extract::State, http::StatusCode};
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::{find::find, permissions::MANAGE, problem::category_problem};
use crate::http::v1::controllers::caller::authorize;

/// `DELETE /v1/partner/categories/{id}` (`204`): only a category nothing uses.
///
/// # Errors
///
/// `403` without the permission to manage categories, `404` when the tenant has
/// no such category, `409` while a customer or vendor uses it.
#[debug_handler]
pub async fn delete(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path(id): Path<String>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, MANAGE).await?;
    find(&ctx, tenant_id, &id)
        .await?
        .delete_unused(&ctx.db)
        .await?
        .map_err(|err| category_problem(&err))?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
