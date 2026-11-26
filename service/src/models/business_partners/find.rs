use loco_rs::prelude::*;

use super::PartnerKind;
use crate::models::_entities::business_partners::{Column, Entity, Model};

impl Model {
    /// The tenant's customer or vendor with this `id`, archived or not. An id of
    /// the other kind is not found.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_in_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        kind: PartnerKind,
        id: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Kind.eq(kind.as_str()))
            .filter(Column::Id.eq(id))
            .one(db)
            .await?)
    }
}
