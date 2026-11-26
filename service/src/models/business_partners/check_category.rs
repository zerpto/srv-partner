use loco_rs::prelude::*;

use super::PartnerKind;
use crate::models::partner_categories;

/// Whether `category_id` is one of the tenant's categories for `kind`.
pub(super) async fn category_fits<C: ConnectionTrait>(
    db: &C,
    tenant_id: Uuid,
    kind: PartnerKind,
    category_id: Uuid,
) -> ModelResult<bool> {
    Ok(
        partner_categories::Model::find_in_tenant(db, tenant_id, category_id)
            .await?
            .is_some_and(|category| category.kind == kind.as_str()),
    )
}
