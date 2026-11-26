use axum::http::{HeaderMap, StatusCode};
use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::{idempotency::IdempotencyKey, problem::ApiResult, session::CurrentSession};

use super::{
    bank_accounts_manage::BANK_ACCOUNTS_MANAGE, partner_problem::partner_problem, render::render,
    require_credit_limit::require_credit_limit, resolve_address::resolve_address, Resource,
};
use crate::{
    http::v1::{
        controllers::caller::{actor_id, authorize},
        requests::partners::CreatePartnerRequest,
    },
    models::business_partners::{Model, PartnerError, PartnerKind},
};

/// Adds an active partner. With an `Idempotency-Key`, a retry returns the same
/// partner instead of a second one.
///
/// # Errors
///
/// `403` without the permission to manage them, or to set a credit limit or a
/// vendor's bank accounts when one is given, `409` for a taken code, `422` for invalid input, an unknown
/// category or a refused address, `503` when the permission or the address
/// cannot be checked.
pub async fn create(
    resource: Resource,
    ctx: &AppContext,
    session: &CurrentSession,
    headers: &HeaderMap,
    body: CreatePartnerRequest,
) -> ApiResult {
    let tenant_id = authorize(session, ctx, resource.manage).await?;
    if body.sets_credit_limit() {
        require_credit_limit(session, ctx).await?;
    }
    if resource.kind == PartnerKind::Vendor && body.sets_bank_accounts() {
        session.require_any(ctx, BANK_ACCOUNTS_MANAGE).await?;
    }

    let caller = tenant_id.to_string();
    let key = IdempotencyKey::from_headers(headers, resource.scope, &caller)?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(ctx).await? {
            if let Ok(id) = Uuid::parse_str(&id) {
                if let Some(partner) =
                    Model::find_in_tenant(&ctx.db, tenant_id, resource.kind, id).await?
                {
                    return render(ctx, StatusCode::CREATED, tenant_id, partner).await;
                }
            }
        }
    }

    // Answered before reference-data is asked; the insert still guards a race.
    if Model::code_taken(&ctx.db, tenant_id, resource.kind, body.trimmed_code(), None).await? {
        return Err(partner_problem(resource, &PartnerError::CodeTaken));
    }
    let address = resolve_address(ctx, body.address_input()).await?;
    let mut new = body.into_domain(resource.kind, address);
    new.actor_id = actor_id(session);
    let partner = Model::create_in_tenant(&ctx.db, tenant_id, resource.kind, new)
        .await?
        .map_err(|err| partner_problem(resource, &err))?;
    if let Some(key) = &key {
        key.remember(ctx, &partner.id.to_string()).await?;
    }
    render(ctx, StatusCode::CREATED, tenant_id, partner).await
}
