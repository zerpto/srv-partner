use axum::http::StatusCode;
use loco_rs::app::AppContext;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::{find::find, partner_problem::partner_problem, render::render, Resource};
use crate::http::v1::controllers::caller::{actor_id, authorize};

/// Makes an archived partner active again.
///
/// # Errors
///
/// `403` without the permission to manage them, `404` when the tenant has no
/// such partner, `409` when it is not archived, `503` when the permission cannot
/// be checked.
pub async fn restore(
    resource: Resource,
    ctx: &AppContext,
    session: &CurrentSession,
    id: &str,
) -> ApiResult {
    let tenant_id = authorize(session, ctx, resource.manage).await?;
    let partner = find(resource, ctx, tenant_id, id).await?;
    // `None` for a caller that is not a user, such as an API key.
    let actor_id = actor_id(session);
    let partner = partner
        .restore(&ctx.db, actor_id)
        .await?
        .map_err(|err| partner_problem(resource, &err))?;
    render(ctx, StatusCode::OK, tenant_id, partner).await
}
