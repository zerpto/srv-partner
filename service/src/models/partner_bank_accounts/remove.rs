use loco_rs::prelude::*;

use crate::{
    events::{
        child_change::ChildChange, publish_bank_account_changed::publish_bank_account_changed,
    },
    models::{
        _entities::partner_bank_accounts::{Column, Entity, Model},
        business_partners::{self, PartnerError},
    },
};

impl Model {
    /// Removes a bank account from `partner` and records the partner's `updated` event,
    /// in one transaction. Removing the primary one leaves none primary.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` when the partner has no such bank account; the outer error is a
    /// failed query.
    pub async fn remove_from(
        db: &DatabaseConnection,
        partner: &business_partners::Model,
        id: Uuid,
        actor_id: Option<Uuid>,
    ) -> ModelResult<std::result::Result<(), PartnerError>> {
        let txn = db.begin().await?;
        let partner = partner.lock(&txn).await?;
        let deleted = Entity::delete_many()
            .filter(Column::TenantId.eq(partner.tenant_id))
            .filter(Column::BusinessPartnerId.eq(partner.id))
            .filter(Column::Id.eq(id))
            .exec(&txn)
            .await?;
        if deleted.rows_affected == 0 {
            return Ok(Err(PartnerError::BankAccountNotFound));
        }
        publish_bank_account_changed(&txn, &partner, id, ChildChange::Removed, actor_id).await?;
        partner
            .record_change(&txn, "bank_accounts", actor_id)
            .await?;
        txn.commit().await?;
        Ok(Ok(()))
    }
}
