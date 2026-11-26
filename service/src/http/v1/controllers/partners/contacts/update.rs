use axum::http::StatusCode;
use loco_rs::app::AppContext;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::{
    super::{find::find, partner_problem::partner_problem, Resource},
    parse_id::parse_id,
    render::render,
};
use crate::{
    http::v1::{
        controllers::caller::{actor_id, authorize},
        requests::partners::UpdateContactRequest,
    },
    models::partner_contacts::Model,
};

/// Changes only the fields sent of one contact.
///
/// # Errors
///
/// `403` without the permission to manage the partner, `404` when the tenant has
/// no such partner or the partner no such contact, `422` for invalid input.
pub async fn update(
    resource: Resource,
    ctx: &AppContext,
    session: &CurrentSession,
    id: &str,
    contact_id: &str,
    body: UpdateContactRequest,
) -> ApiResult {
    let tenant_id = authorize(session, ctx, resource.manage).await?;
    let partner = find(resource, ctx, tenant_id, id).await?;
    let contact_id = parse_id(resource, contact_id)?;
    let contact = Model::change_on(
        &ctx.db,
        &partner,
        contact_id,
        body.into_domain(),
        actor_id(session),
    )
    .await?
    .map_err(|err| partner_problem(resource, &err))?;
    Ok(render(StatusCode::OK, &contact))
}
