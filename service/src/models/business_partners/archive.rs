use loco_rs::prelude::*;

use super::PartnerStatus;
use crate::{
    events::{partner_event::PartnerEvent, publish::publish},
    models::_entities::business_partners::{Entity, Model},
};

impl Model {
    /// Archives the partner and records its `archived` event, in one transaction.
    ///
    /// Archiving an archived partner changes nothing and publishes nothing; the row is locked so
    /// two requests that race publish one event.
    ///
    /// `actor_id` is the user who asked, `None` when no user did.
    ///
    /// The caller has already checked, with invoicing, that no document is open
    /// against the partner (`grpc::open_documents`).
    ///
    /// # Errors
    ///
    /// When the query or the update fails.
    pub async fn archive(
        self,
        db: &DatabaseConnection,
        actor_id: Option<Uuid>,
    ) -> ModelResult<Self> {
        if self.status == PartnerStatus::Archived.as_str() {
            return Ok(self);
        }
        let txn = db.begin().await?;
        let current = Entity::find_by_id(self.id)
            .lock_exclusive()
            .one(&txn)
            .await?
            .unwrap_or(self);
        if current.status == PartnerStatus::Archived.as_str() {
            return Ok(current);
        }
        let mut partner = current.into_active_model();
        partner.updated_by = ActiveValue::set(actor_id);
        partner.status = ActiveValue::set(PartnerStatus::Archived.as_str().to_string());
        let partner = partner.update(&txn).await?;
        publish(&txn, &partner, PartnerEvent::Archived, None).await?;
        txn.commit().await?;
        Ok(partner)
    }
}
