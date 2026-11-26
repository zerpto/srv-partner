use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::http::{
    problem::{ApiResult, Problem},
    session::CurrentSession,
};

use super::{find::find, Resource};
use crate::{
    grpc::open_documents::count_open,
    http::v1::controllers::caller::{actor_id, authorize},
    models::business_partners::PartnerStatus,
};

/// Archives the partner. Partners are never deleted, because their documents
/// keep pointing to them. Archiving an archived partner is a no-op.
///
/// Invoicing is asked first: a customer with open invoices (or a vendor with open bills) is refused
/// with `409`.
///
/// While invoicing is not configured the check is skipped; once it is, an unreachable invoicing
/// fails closed (`503`).
///
/// # Errors
///
/// `403` without the permission to manage them, `404` when the tenant has no
/// such partner, `409` for open invoices or bills, `503` when the permission or
/// the open documents cannot be checked.
pub async fn archive(
    resource: Resource,
    ctx: &AppContext,
    session: &CurrentSession,
    id: &str,
) -> ApiResult {
    let tenant_id = authorize(session, ctx, resource.manage).await?;
    let partner = find(resource, ctx, tenant_id, id).await?;
    if partner.status == PartnerStatus::Archived.as_str() {
        return Ok(StatusCode::NO_CONTENT.into_response());
    }
    let open = count_open(ctx, resource.kind, tenant_id, partner.id).await?;
    if open.is_some_and(|count| count > 0) {
        let (code, message) = resource.open_documents;
        return Err(Problem::conflict(code, message));
    }
    partner.archive(&ctx.db, actor_id(session)).await?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
