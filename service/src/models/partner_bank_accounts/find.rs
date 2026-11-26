use loco_rs::prelude::*;

use crate::models::_entities::partner_bank_accounts::{Column, Entity, Model};

impl Model {
    /// The bank account with this `id` of one of the tenant's partners.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn find_for_partner<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        partner_id: Uuid,
        id: Uuid,
    ) -> ModelResult<Option<Self>> {
        Ok(Entity::find()
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::BusinessPartnerId.eq(partner_id))
            .filter(Column::Id.eq(id))
            .one(db)
            .await?)
    }
}
