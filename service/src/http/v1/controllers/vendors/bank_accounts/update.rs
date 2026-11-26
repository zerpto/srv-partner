use axum::{extract::State, http::StatusCode};
use loco_rs::prelude::*;
use zerpto_core::{
    http::{problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::{super::resource::RESOURCE, parse_id::parse_id, render::render};
use crate::{
    http::v1::{
        controllers::{
            caller::{actor_id, authorize},
            partners::{find, partner_problem, BANK_ACCOUNTS_MANAGE},
        },
        requests::partners::UpdateBankAccountRequest,
    },
    models::partner_bank_accounts::Model,
};

/// `PATCH /v1/partner/vendors/{id}/bank-accounts/{bank_account_id}`
///
/// # Errors
///
/// `403` without the permission to manage bank accounts, `404` when the tenant
/// has no such vendor or account, `422` for invalid input.
#[debug_handler]
pub async fn update(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    Path((id, bank_account_id)): Path<(String, String)>,
    ValidatedJson(body): ValidatedJson<UpdateBankAccountRequest>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, BANK_ACCOUNTS_MANAGE).await?;
    let vendor = find(RESOURCE, &ctx, tenant_id, &id).await?;
    let account_id = parse_id(&bank_account_id)?;
    let account = Model::change_on(
        &ctx.db,
        &vendor,
        account_id,
        body.into_domain(),
        actor_id(&session),
    )
    .await?
    .map_err(|err| partner_problem(RESOURCE, &err))?;
    Ok(render(StatusCode::OK, &account))
}
