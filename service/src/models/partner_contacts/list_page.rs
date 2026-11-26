use loco_rs::{model::query::PageResponse, prelude::*};

use crate::models::_entities::partner_contacts::{Column, Entity, Model};

impl Model {
    /// A page of one partner's contacts, the primary one first and then by name.
    ///
    /// # Errors
    ///
    /// When the query fails.
    pub async fn list_page(
        db: &DatabaseConnection,
        tenant_id: Uuid,
        partner_id: Uuid,
        pagination: &query::PaginationQuery,
    ) -> ModelResult<PageResponse<Self>> {
        let condition = Condition::all()
            .add(Column::TenantId.eq(tenant_id))
            .add(Column::BusinessPartnerId.eq(partner_id));
        let select = Entity::find()
            .order_by_desc(Column::IsPrimary)
            .order_by_asc(Column::Name)
            .order_by_asc(Column::Id);
        query::paginate(db, select, Some(condition), pagination)
            .await
            .map_err(ModelError::wrap)
    }
}
