use loco_rs::app::AppContext;
use uuid::Uuid;
use zerpto_core::http::{ids::ApiIds, problem::Problem};

use crate::{http::ids::CATEGORY, models::partner_categories::Model};

/// The tenant's category an API id names, or `404`.
pub(super) async fn find(ctx: &AppContext, tenant_id: Uuid, id: &str) -> Result<Model, Problem> {
    let id = ApiIds::new(CATEGORY).require(id)?;
    Model::find_in_tenant(&ctx.db, tenant_id, id)
        .await?
        .ok_or_else(|| Problem::not_found("No such category."))
}
