use axum::http::StatusCode;
use loco_rs::app::AppContext;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::{
    find::find, partner_problem::partner_problem, render::render,
    require_credit_limit::require_credit_limit, resolve_address::resolve_address, Resource,
};
use crate::{
    http::v1::{
        controllers::caller::{actor_id, authorize},
        requests::partners::UpdatePartnerRequest,
    },
    models::business_partners::{Model, PartnerError},
};

/// Changes only the fields sent. Status is not one of them.
///
/// # Errors
///
/// `403` without the permission to manage them, or to change the credit limit
/// when the body does, `404` when the tenant has no such partner, `409` for a
/// taken code, `422` for invalid input, an unknown category or a refused
/// address, `503` when the permission or the address cannot be checked.
pub async fn update(
    resource: Resource,
    ctx: &AppContext,
    session: &CurrentSession,
    id: &str,
    mut body: UpdatePartnerRequest,
) -> ApiResult {
    let tenant_id = authorize(session, ctx, resource.manage).await?;
    let partner = find(resource, ctx, tenant_id, id).await?;
    if body.changes_credit_limit(partner.credit_limit) {
        require_credit_limit(session, ctx).await?;
    }
    if let Some(code) = body.trimmed_code() {
        if code != partner.code
            && Model::code_taken(&ctx.db, tenant_id, resource.kind, code, Some(partner.id)).await?
        {
            return Err(partner_problem(resource, &PartnerError::CodeTaken));
        }
    }
    let address = resolve_address(ctx, body.address_input()).await?;
    let mut changes = body.into_domain(resource.kind, address);
    changes.actor_id = actor_id(session);
    let partner = partner
        .apply(&ctx.db, changes)
        .await?
        .map_err(|err| partner_problem(resource, &err))?;
    render(ctx, StatusCode::OK, tenant_id, partner).await
}
