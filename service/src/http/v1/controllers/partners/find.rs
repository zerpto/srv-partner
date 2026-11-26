use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::{ids::ApiIds, problem::Problem};

use super::Resource;
use crate::models::business_partners::Model;

/// The tenant's partner of this kind an API id names, or `404`. An id with the
/// other kind's prefix is a `404` too.
///
/// # Errors
///
/// `404 not_found` when there is none; a failed query is a `500`.
pub async fn find(
    resource: Resource,
    ctx: &AppContext,
    tenant_id: Uuid,
    id: &str,
) -> Result<Model, Problem> {
    let id = ApiIds::new(resource.kind.id_prefix()).require(id)?;
    Model::find_in_tenant(&ctx.db, tenant_id, resource.kind, id)
        .await?
        .ok_or_else(|| Problem::not_found(format!("No such {}.", resource.noun)))
}
