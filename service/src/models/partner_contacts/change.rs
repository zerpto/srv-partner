use loco_rs::prelude::*;

use super::ContactChanges;
use crate::{
    events::{child_change::ChildChange, publish_contact_changed::publish_contact_changed},
    models::{
        _entities::partner_contacts::Model,
        business_partners::{self, PartnerError},
    },
};

impl Model {
    /// Changes one of `partner`'s contacts and, when something really changed,
    /// records the partner's `updated` event, in one transaction. Making it
    /// primary takes that from the others.
    ///
    /// # Errors
    ///
    /// `Ok(Err(..))` when the partner has no such contact; the outer error is a
    /// failed query.
    pub async fn change_on(
        db: &DatabaseConnection,
        partner: &business_partners::Model,
        id: Uuid,
        changes: ContactChanges,
        actor_id: Option<Uuid>,
    ) -> ModelResult<std::result::Result<Self, PartnerError>> {
        let txn = db.begin().await?;
        let partner = partner.lock(&txn).await?;
        let Some(contact) = Self::find_for_partner(&txn, partner.tenant_id, partner.id, id).await?
        else {
            return Ok(Err(PartnerError::ContactNotFound));
        };
        if !changes.differ_from(&contact) {
            return Ok(Ok(contact));
        }
        if changes.primary == Some(true) && !contact.is_primary {
            Self::clear_primary(&txn, partner.tenant_id, partner.id).await?;
        }
        let mut contact = contact.into_active_model();
        if let Some(name) = changes.name {
            contact.name = ActiveValue::set(name);
        }
        if let Some(role) = changes.role {
            contact.role = ActiveValue::set(role.as_str().to_string());
        }
        if let Some(email) = changes.email.into_change() {
            contact.email = ActiveValue::set(email);
        }
        if let Some(phone) = changes.phone.into_change() {
            contact.phone = ActiveValue::set(phone);
        }
        if let Some(primary) = changes.primary {
            contact.is_primary = ActiveValue::set(primary);
        }
        let contact = contact.update(&txn).await?;
        publish_contact_changed(&txn, &partner, contact.id, ChildChange::Updated, actor_id).await?;
        partner.record_change(&txn, "contacts", actor_id).await?;
        txn.commit().await?;
        Ok(Ok(contact))
    }
}
