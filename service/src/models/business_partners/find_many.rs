use loco_rs::prelude::*;

use super::PartnerKind;
use crate::models::_entities::business_partners::{Column, Entity, Model};

impl Model {
    /// The tenant's customers or vendors among `ids`, archived ones included.
    /// Ids of the other kind, of another tenant or unknown are left out.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_many_in_tenant<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        kind: PartnerKind,
        ids: Vec<Uuid>,
    ) -> ModelResult<Vec<Self>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::Kind.eq(kind.as_str()))
            .filter(Column::Id.is_in(ids))
            .all(db)
            .await?)
    }
}
