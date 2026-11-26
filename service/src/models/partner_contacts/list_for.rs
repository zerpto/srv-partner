use loco_rs::prelude::*;

use crate::models::_entities::partner_contacts::{Column, Entity, Model};

impl Model {
    /// All the contacts of the tenant's partners in `partner_ids`, the primary one
    /// first and then by name.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn list_for_partners<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        partner_ids: Vec<Uuid>,
    ) -> ModelResult<Vec<Self>> {
        if partner_ids.is_empty() {
            return Ok(Vec::new());
        }
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::BusinessPartnerId.is_in(partner_ids))
            .order_by_desc(Column::IsPrimary)
            .order_by_asc(Column::Name)
            .order_by_asc(Column::Id)
            .all(db)
            .await?)
    }
}
