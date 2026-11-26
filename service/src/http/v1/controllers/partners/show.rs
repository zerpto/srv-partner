use axum::http::StatusCode;
use loco_rs::app::AppContext;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::{find::find, render::render, Resource};
use crate::http::v1::controllers::caller::authorize;

/// One partner of this kind, archived or not.
///
/// # Errors
///
/// `403` without the permission to see it, `404` when the tenant has no such
/// partner.
pub async fn show(
    resource: Resource,
    ctx: &AppContext,
    session: &CurrentSession,
    id: &str,
) -> ApiResult {
    let tenant_id = authorize(session, ctx, resource.read).await?;
    let partner = find(resource, ctx, tenant_id, id).await?;
    render(ctx, StatusCode::OK, tenant_id, partner).await
}
