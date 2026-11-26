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

use super::permissions::READ;
use crate::{
    http::v1::{
        controllers::caller::authorize, requests::categories::ListCategoriesQuery,
        response::category::PartnerCategory,
    },
    models::partner_categories::Model,
};

/// `GET /v1/partner/categories`: the categories by name.
///
/// # Errors
///
/// `403` without the permission to see them, `400` for a bad filter or page.
#[debug_handler]
pub async fn list(
    session: CurrentSession,
    State(ctx): State<AppContext>,
    uri: Uri,
    Query(query): Query<ListCategoriesQuery>,
    Query(paging): Query<Paging>,
) -> ApiResult {
    let tenant_id = authorize(&session, &ctx, READ).await?;
    let pagination = paging.resolve()?;
    let page = Model::list_for_tenant(
        &ctx.db,
        tenant_id,
        query.kind()?,
        query.q.as_deref(),
        &pagination,
    )
    .await?;
    Ok(json(
        StatusCode::OK,
        page.page
            .iter()
            .map(PartnerCategory::from)
            .collect::<Vec<_>>(),
        PageListMeta {
            pagination: PagePagination::new(&page.meta, &uri),
        },
    ))
}
