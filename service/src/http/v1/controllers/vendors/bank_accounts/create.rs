use axum::{
    extract::State,
    http::{HeaderMap, StatusCode},
};
use loco_rs::prelude::*;
use uuid::Uuid;
use zerpto_core::{
    http::{idempotency::IdempotencyKey, problem::ApiResult, session::CurrentSession},
    validation::ValidatedJson,
};

use super::{super::resource::RESOURCE, render::render};
use crate::{
    http::v1::{
        controllers::{
            caller::{actor_id, authorize},
            partners::{find, partner_problem, BANK_ACCOUNTS_MANAGE},
        },
        requests::partners::BankAccountRequest,
    },
    models::partner_bank_accounts::Model,
};

/// `POST /v1/partner/vendors/{id}/bank-accounts`. With an `Idempotency-Key`, a
/// retry returns the same account.
///
/// # Errors
///
/// `403` without the permission to manage bank accounts, `404` when the tenant
/// has no such vendor, `422` for invalid input or one account too many.
#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    Path(id): Path<String>,
    ValidatedJson(body): ValidatedJson<BankAccountRequest>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, BANK_ACCOUNTS_MANAGE).await?;
    let vendor = find(RESOURCE, &ctx, tenant_id, &id).await?;

    // The vendor is part of the operation: one key adds to one vendor.
    let operation = format!("partner.vendors.bank-accounts.{}", vendor.id);
    let key = IdempotencyKey::from_headers(&headers, &operation, &tenant_id.to_string())?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(&ctx).await? {
            if let Ok(id) = Uuid::parse_str(&id) {
                if let Some(account) =
                    Model::find_for_partner(&ctx.db, tenant_id, vendor.id, id).await?
                {
                    return Ok(render(StatusCode::CREATED, &account));
                }
            }
        }
    }

    let account = Model::add_to(&ctx.db, &vendor, body.into_domain(), actor_id(&session))
        .await?
        .map_err(|err| partner_problem(RESOURCE, &err))?;
    if let Some(key) = &key {
        key.remember(&ctx, &account.id.to_string()).await?;
    }
    Ok(render(StatusCode::CREATED, &account))
}
