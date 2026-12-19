use loco_rs::prelude::*;

use crate::models::_entities::partner_seeds::{Column, Entity, Model};

impl Model {
    /// Whether the tenant has the marker `name`.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn exists_for_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        name: &str,
    ) -> ModelResult<bool> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Name.eq(name))
            .one(db)
            .await?
            .is_some())
    }
}
