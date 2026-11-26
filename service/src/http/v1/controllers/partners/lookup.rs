use axum::http::StatusCode;
use loco_rs::prelude::*;
use zerpto_core::{
    helpers::json,
    http::{envelope::EmptyMeta, problem::ApiResult, session::CurrentSession},
};

use super::Resource;
use crate::{
    http::v1::{
        controllers::caller::authorize,
        requests::partners::LookupQuery,
        response::partner_lookup::{PartnerLookup, PartnerLookupHit},
    },
    models::business_partners::Model,
};

/// Who already uses a tax ID (NPWP) or a code, archived partners included. Each value asked is
/// answered with the owner's id, code, name and status, or `null`.
///
/// # Errors
///
/// `403` without the permission to see them, `400` when neither value is sent.
pub async fn lookup(
    resource: Resource,
    ctx: &AppContext,
    session: &CurrentSession,
    query: LookupQuery,
) -> ApiResult {
    let tenant_id = authorize(session, ctx, resource.read).await?;
    let lookup = query.into_domain(resource.kind)?;
    let by_tax_id = match &lookup.tax_id {
        Some(tax_id) => {
            Model::find_by_tax_id(&ctx.db, tenant_id, resource.kind, tax_id, lookup.exclude_id)
                .await?
        }
        None => None,
    };
    let by_code = match &lookup.code {
        Some(code) => {
            Model::find_by_code(&ctx.db, tenant_id, resource.kind, code, lookup.exclude_id).await?
        }
        None => None,
    };
    Ok(json(
        StatusCode::OK,
        PartnerLookup {
            tax_id: by_tax_id.as_ref().map(PartnerLookupHit::from),
            code: by_code.as_ref().map(PartnerLookupHit::from),
        },
        EmptyMeta::default(),
    ))
}
