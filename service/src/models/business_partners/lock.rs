use loco_rs::prelude::*;

use crate::models::_entities::business_partners::{Column, Entity, Model};

impl Model {
    /// Locks the partner's row until the transaction ends, so changes to its
    /// contacts and bank accounts take turns.
    pub(crate) async fn lock<C: ConnectionTrait>(&self, db: &C) -> ModelResult<Self> {
        Entity::find_by_id(self.id)
            .filter(Column::TenantId.eq(self.tenant_id))
            .lock_exclusive()
            .one(db)
            .await?
            .ok_or(ModelError::EntityNotFound)
    }
}
