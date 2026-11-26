use loco_rs::prelude::*;

use super::{PartnerError, PartnerStatus};
use crate::{
    events::{partner_event::PartnerEvent, publish::publish},
    models::_entities::business_partners::{Entity, Model},
};

impl Model {
    /// Makes an archived partner active again, everything else unchanged, and records its
    /// `restored` event, in one transaction.
    ///
    /// The row is locked so two requests that race publish one event.
    ///
    /// `actor_id` is the user who asked, `None` when no user did.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` when the partner is not archived; the outer error is a
    /// failed query.
    pub async fn restore(
        self,
        db: &DatabaseConnection,
        actor_id: Option<Uuid>,
    ) -> ModelResult<std::result::Result<Self, PartnerError>> {
        let txn = db.begin().await?;
        let current = Entity::find_by_id(self.id)
            .lock_exclusive()
            .one(&txn)
            .await?
            .unwrap_or(self);
        if current.status != PartnerStatus::Archived.as_str() {
            return Ok(Err(PartnerError::NotArchived));
        }
        let mut partner = current.into_active_model();
        partner.updated_by = ActiveValue::set(actor_id);
        partner.status = ActiveValue::set(PartnerStatus::Active.as_str().to_string());
        let partner = partner.update(&txn).await?;
        publish(&txn, &partner, PartnerEvent::Restored { actor_id }, None).await?;
        txn.commit().await?;
        Ok(Ok(partner))
    }
}
