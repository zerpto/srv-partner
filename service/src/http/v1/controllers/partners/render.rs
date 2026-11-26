use axum::http::StatusCode;
use loco_rs::prelude::*;
use uuid::Uuid;
use zerpto_core::{
    helpers::json,
    http::{
        envelope::EmptyMeta,
        problem::{ApiResult, Problem},
    },
};

use crate::{http::v1::response::partner_body::PartnerBody, models::business_partners::Model};

/// One partner with its category name and bank accounts.
pub(super) async fn render(
    ctx: &AppContext,
    status: StatusCode,
    tenant_id: Uuid,
    partner: Model,
) -> ApiResult {
    let details = Model::with_details(&ctx.db, tenant_id, vec![partner])
        .await?
        .pop()
        .ok_or_else(|| Problem::not_found("Not found."))?;
    Ok(json(
        status,
        PartnerBody::from(&details),
        EmptyMeta::default(),
    ))
}
