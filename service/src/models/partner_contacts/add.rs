use loco_rs::prelude::*;

use super::{ContactInput, MAX_CONTACTS};
use crate::{
    events::{child_change::ChildChange, publish_contact_changed::publish_contact_changed},
    models::{
        _entities::partner_contacts::{Column, Entity, Model},
        business_partners::{self, PartnerError},
    },
};

impl Model {
    /// Adds a contact to `partner` and records the partner's `updated` event, in
    /// one transaction, and `contact.changed`. `actor_id` is the user who asked, `None` when no
    /// user did. A new primary one takes over from the old.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` when the partner already has the most it may; the outer
    /// error is a failed query.
    pub async fn add_to(
        db: &DatabaseConnection,
        partner: &business_partners::Model,
        input: ContactInput,
        actor_id: Option<Uuid>,
    ) -> ModelResult<std::result::Result<Self, PartnerError>> {
        let txn = db.begin().await?;
        let partner = partner.lock(&txn).await?;
        let count = Entity::find()
            .filter(Column::TenantId.eq(partner.tenant_id))
            .filter(Column::BusinessPartnerId.eq(partner.id))
            .count(&txn)
            .await?;
        if count >= MAX_CONTACTS as u64 {
            return Ok(Err(PartnerError::TooManyContacts));
        }
        if input.primary {
            Self::clear_primary(&txn, partner.tenant_id, partner.id).await?;
        }
        let added = Self::insert_for(&txn, partner.tenant_id, partner.id, input).await?;
        publish_contact_changed(&txn, &partner, added.id, ChildChange::Added, actor_id).await?;
        partner.record_change(&txn, "contacts", actor_id).await?;
        txn.commit().await?;
        Ok(Ok(added))
    }
}
