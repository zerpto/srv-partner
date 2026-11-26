use axum::http::{StatusCode, Uri};
use loco_rs::prelude::*;
use zerpto_core::{
    helpers::json,
    http::{envelope::PagePagination, paging::Paging, problem::ApiResult, session::CurrentSession},
};

use super::Resource;
use crate::{
    http::v1::{
        controllers::caller::authorize,
        requests::partners::ListPartnersQuery,
        response::{partner_body::PartnerBody, partner_list_meta::PartnerListMeta},
    },
    models::business_partners::Model,
};

/// The tenant's partners of this kind, archived ones included unless filtered
/// out.
///
/// # Errors
///
/// `403` without the permission to see them, `400` for a bad filter or page.
pub async fn list(
    resource: Resource,
    ctx: &AppContext,
    session: &CurrentSession,
    uri: &Uri,
    query: ListPartnersQuery,
    paging: &Paging,
) -> ApiResult {
    let tenant_id = authorize(session, ctx, resource.read).await?;
    let pagination = paging.resolve()?;
    let (filter, sort) = query.into_domain(resource.kind)?;
    let page = Model::list_for_tenant(
        &ctx.db,
        tenant_id,
        resource.kind,
        &filter,
        sort,
        &pagination,
    )
    .await?;
    let counts = Model::count_by_status(&ctx.db, tenant_id, resource.kind).await?;
    let details = Model::with_details(&ctx.db, tenant_id, page.page).await?;
    Ok(json(
        StatusCode::OK,
        details.iter().map(PartnerBody::from).collect::<Vec<_>>(),
        PartnerListMeta {
            pagination: PagePagination::new(&page.meta, uri),
            counts: counts.into(),
        },
    ))
}
