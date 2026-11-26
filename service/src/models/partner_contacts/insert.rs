use loco_rs::prelude::*;

use super::ContactInput;
use crate::models::_entities::partner_contacts::{ActiveModel, Model};

impl Model {
    /// Stores one contact. The caller holds the transaction and has checked the
    /// partner's limit and primary contact.
    pub(crate) async fn insert_for<C: ConnectionTrait>(
        db: &C,
        tenant_id: Uuid,
        partner_id: Uuid,
        input: ContactInput,
    ) -> ModelResult<Self> {
        Ok(ActiveModel {
            tenant_id: ActiveValue::set(tenant_id),
            business_partner_id: ActiveValue::set(partner_id),
            name: ActiveValue::set(input.name),
            role: ActiveValue::set(input.role.as_str().to_string()),
            email: ActiveValue::set(input.email),
            phone: ActiveValue::set(input.phone),
            is_primary: ActiveValue::set(input.primary),
            ..Default::default()
        }
        .insert(db)
        .await?)
    }
}
