use loco_rs::prelude::*;

use crate::models::_entities::partner_categories::{Column, Entity, Model};

impl Model {
    /// The tenant's categories among `ids`.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_many_in_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        ids: Vec<Uuid>,
    ) -> ModelResult<Vec<Self>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Id.is_in(ids))
            .all(db)
            .await?)
    }
}
