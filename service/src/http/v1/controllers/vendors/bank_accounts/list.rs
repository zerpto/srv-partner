use axum::{
    extract::State,
    http::{StatusCode, Uri},
};
use loco_rs::prelude::*;
use zerpto_core::{
    helpers::json,
    http::{
        envelope::{PageListMeta, PagePagination},
        paging::Paging,
        problem::ApiResult,
        session::CurrentSession,
    },
};

use super::super::resource::RESOURCE;
use crate::{
    http::v1::{
        controllers::{caller::authorize, partners::find},
        response::bank_account::VendorBankAccount,
    },
    models::partner_bank_accounts::Model,
};

/// `GET /v1/partner/vendors/{id}/bank-accounts`: the primary one first, then by
/// bank name.
///
/// # Errors
///
/// `403` without the permission to see vendors, `404` when the tenant has no
/// such vendor, `400` for a bad page.
#[debug_handler]
pub async fn list(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    uri: Uri,
    Path(id): Path<String>,
    Query(paging): Query<Paging>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, RESOURCE.read).await?;
    let vendor = find(RESOURCE, &ctx, tenant_id, &id).await?;
    let pagination = paging.resolve()?;
    let page = Model::list_page(&ctx.db, tenant_id, vendor.id, &pagination).await?;
    Ok(json(
        StatusCode::OK,
        page.page
            .iter()
            .map(VendorBankAccount::from)
            .collect::<Vec<_>>(),
        PageListMeta {
            pagination: PagePagination::new(&page.meta, &uri),
        },
    ))
}
