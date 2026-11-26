use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::{
    super::{find::find, partner_problem::partner_problem, Resource},
    parse_id::parse_id,
};
use crate::{
    http::v1::controllers::caller::{actor_id, authorize},
    models::partner_contacts::Model,
};

/// Removes one contact (`204`).
///
/// # Errors
///
/// `403` without the permission to manage the partner, `404` when the tenant has
/// no such partner or the partner no such contact.
pub async fn delete(
    resource: Resource,
    ctx: &AppContext,
    session: &CurrentSession,
    id: &str,
    contact_id: &str,
) -> ApiResult {
    let tenant_id = authorize(session, ctx, resource.manage).await?;
    let partner = find(resource, ctx, tenant_id, id).await?;
    let contact_id = parse_id(resource, contact_id)?;
    Model::remove_from(&ctx.db, &partner, contact_id, actor_id(session))
        .await?
        .map_err(|err| partner_problem(resource, &err))?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
