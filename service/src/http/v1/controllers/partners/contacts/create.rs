use axum::http::{HeaderMap, StatusCode};
use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::{idempotency::IdempotencyKey, problem::ApiResult, session::CurrentSession};

use super::{
    super::{find::find, partner_problem::partner_problem, Resource},
    render::render,
};
use crate::{
    http::v1::{
        controllers::caller::{actor_id, authorize},
        requests::partners::ContactRequest,
    },
    models::partner_contacts::Model,
};

/// Adds a contact. With an `Idempotency-Key`, a retry returns the same one.
///
/// # Errors
///
/// `403` without the permission to manage the partner, `404` when the tenant has
/// no such partner, `422` for invalid input or one contact too many.
pub async fn create(
    resource: Resource,
    ctx: &AppContext,
    session: &CurrentSession,
    headers: &HeaderMap,
    id: &str,
    body: ContactRequest,
) -> ApiResult {
    let tenant_id = authorize(session, ctx, resource.manage).await?;
    let partner = find(resource, ctx, tenant_id, id).await?;

    // The partner is part of the operation: one key adds to one partner.
    let operation = format!("{}.contacts.{}", resource.scope, partner.id);
    let key = IdempotencyKey::from_headers(headers, &operation, &tenant_id.to_string())?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(ctx).await? {
            if let Ok(id) = Uuid::parse_str(&id) {
                if let Some(contact) =
                    Model::find_for_partner(&ctx.db, tenant_id, partner.id, id).await?
                {
                    return Ok(render(StatusCode::CREATED, &contact));
                }
            }
        }
    }

    let contact = Model::add_to(&ctx.db, &partner, body.into_domain(), actor_id(session))
        .await?
        .map_err(|err| partner_problem(resource, &err))?;
    if let Some(key) = &key {
        key.remember(ctx, &contact.id.to_string()).await?;
    }
    Ok(render(StatusCode::CREATED, &contact))
}
