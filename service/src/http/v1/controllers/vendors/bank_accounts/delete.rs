use axum::{extract::State, http::StatusCode};
use loco_rs::prelude::*;
use zerpto_core::http::{problem::ApiResult, session::CurrentSession};

use super::{super::resource::RESOURCE, parse_id::parse_id};
use crate::{
    http::v1::controllers::{
        caller::{actor_id, authorize},
        partners::{find, partner_problem, BANK_ACCOUNTS_MANAGE},
    },
    models::partner_bank_accounts::Model,
};

/// `DELETE /v1/partner/vendors/{id}/bank-accounts/{bank_account_id}` (`204`)
///
/// # Errors
///
/// `403` without the permission to manage bank accounts, `404` when the tenant
/// has no such vendor or account.
#[debug_handler]
pub async fn delete(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path((id, bank_account_id)): Path<(String, String)>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, BANK_ACCOUNTS_MANAGE).await?;
    let vendor = find(RESOURCE, &ctx, tenant_id, &id).await?;
    let account_id = parse_id(&bank_account_id)?;
    Model::remove_from(&ctx.db, &vendor, account_id, actor_id(&session))
        .await?
        .map_err(|err| partner_problem(RESOURCE, &err))?;
    Ok(StatusCode::NO_CONTENT.into_response())
}
