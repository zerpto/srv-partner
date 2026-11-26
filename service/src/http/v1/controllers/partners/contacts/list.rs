use axum::http::{StatusCode, Uri};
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

use super::super::{find::find, Resource};
use crate::{
    http::v1::{controllers::caller::authorize, response::contact::PartnerContact},
    models::partner_contacts::Model,
};

/// A page of a partner's contacts, the primary one first and then by name.
///
/// # Errors
///
/// `403` without the permission to see the partner, `404` when the tenant has
/// no such partner, `400` for a bad page.
pub async fn list(
    resource: Resource,
    ctx: &AppContext,
    session: &CurrentSession,
    uri: &Uri,
    id: &str,
    paging: &Paging,
) -> ApiResult {
    let tenant_id = authorize(session, ctx, resource.read).await?;
    let partner = find(resource, ctx, tenant_id, id).await?;
    let pagination = paging.resolve()?;
    let page = Model::list_page(&ctx.db, tenant_id, partner.id, &pagination).await?;
    Ok(json(
        StatusCode::OK,
        page.page
            .iter()
            .map(PartnerContact::from)
            .collect::<Vec<_>>(),
        PageListMeta {
            pagination: PagePagination::new(&page.meta, uri),
        },
    ))
}
