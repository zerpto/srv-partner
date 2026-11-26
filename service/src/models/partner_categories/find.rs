use loco_rs::prelude::*;

use crate::models::_entities::partner_categories::{Column, Entity, Model};

impl Model {
    /// The tenant's category with this `id`, of either kind.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_in_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        id: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.eq(id))
            .one(db)
            .await?)
    }
}
