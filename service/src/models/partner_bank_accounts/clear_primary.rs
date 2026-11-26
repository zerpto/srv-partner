use loco_rs::prelude::*;

use crate::models::_entities::partner_bank_accounts::{Column, Entity, Model};

impl Model {
    /// Leaves the partner with no primary bank account, before another becomes it.
    pub(super) async fn clear_primary<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        partner_id: Uuid,
    ) -> ModelResult<()> {
        Entity::update_many()
            .col_expr(Column::IsPrimary, Expr::value(false))
            .col_expr(
                Column::UpdatedAt,
                Expr::value(chrono::Utc::now().fixed_offset()),
            )
            .filter(Column::TenantId.eq(tenant_id))
            .filter(Column::BusinessPartnerId.eq(partner_id))
            .filter(Column::IsPrimary.eq(true))
            .exec(db)
            .await?;
        Ok(())
    }
}
