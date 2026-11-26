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

use super::{permissions::MANAGE, problem::category_problem, render::render};
use crate::{
    http::v1::{controllers::caller::authorize, requests::categories::CreateCategoryRequest},
    models::partner_categories::Model,
};

/// `POST /v1/partner/categories`. With an `Idempotency-Key`, a retry returns
/// the same category.
///
/// # Errors
///
/// `403` without the permission to manage categories, `409` for a taken name,
/// `422` for invalid input, `503` when the permission cannot be checked.
#[debug_handler]
pub async fn create(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    headers: HeaderMap,
    ValidatedJson(body): ValidatedJson<CreateCategoryRequest>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, MANAGE).await?;

    let caller = tenant_id.to_string();
    let key = IdempotencyKey::from_headers(&headers, "partner.categories", &caller)?;
    if let Some(key) = &key {
        if let Some(id) = key.recall(&ctx).await? {
            if let Ok(id) = Uuid::parse_str(&id) {
                if let Some(category) = Model::find_in_tenant(&ctx.db, tenant_id, id).await? {
                    return Ok(render(StatusCode::CREATED, &category));
                }
            }
        }
    }

    let (kind, name) = body.into_domain();
    let category = Model::create_in_tenant(&ctx.db, tenant_id, kind, name)
        .await?
        .map_err(|err| category_problem(&err))?;
    if let Some(key) = &key {
        key.remember(&ctx, &category.id.to_string()).await?;
    }
    Ok(render(StatusCode::CREATED, &category))
}
