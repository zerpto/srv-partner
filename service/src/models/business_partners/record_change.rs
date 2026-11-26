use loco_rs::prelude::*;

use crate::{
    events::{partner_event::PartnerEvent, publish::publish},
    models::_entities::business_partners::Model,
};

impl Model {
    /// Records that `field`, kept in rows of its own, changed: moves `updated_at` and records the
    /// `updated` event, which names the field and carries none of its values.
    ///
    /// `actor_id` is the user who made the change, `None` when no user did.
    ///
    /// Call it inside the transaction of the change.
    pub(crate) async fn record_change<C: ConnectionTrait>(
        self,
        db: &C,
        field: &'static str,
        actor_id: Option<Uuid>,
    ) -> ModelResult<()> {
        // `before_save` sets `updated_at`.
        let mut partner = self.into_active_model();
        partner.updated_by = ActiveValue::set(actor_id);
        let partner = partner.update(db).await?;
        publish(db, &partner, PartnerEvent::Updated, Some(&[field])).await?;
        Ok(())
    }
}
