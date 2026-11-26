use sea_orm::{ConnectionTrait, DbErr};
use serde_json::json;
use zerpto_core::events::{envelope::EventEnvelope, outbox};

use super::{partner_data::partner_data, partner_event::PartnerEvent};
use crate::models::business_partners::{Model, PartnerKind};

/// Records a partner event in the outbox.
///
/// Pass the **same transaction** that holds the change, so both commit or neither does; the relay
/// publishes it afterwards on `zerpto.partner.<kind>.<event>`.
///
/// `changed_fields` is for [`PartnerEvent::Updated`] only.
///
/// # Errors
///
/// When the insert fails.
pub async fn publish<C: ConnectionTrait>(
    db: &C,
    partner: &Model,
    event: PartnerEvent,
    changed_fields: Option<&[&str]>,
) -> Result<(), DbErr> {
    let kind = PartnerKind::parse(&partner.kind).unwrap_or(PartnerKind::Customer);
    let event_type = format!("{}.{}", kind.as_str(), event.as_str());
    let subject = format!("zerpto.partner.{event_type}");
    let mut data = partner_data(partner, changed_fields);
    // `restored` requires `actor_id`, `null` when no user did it.
    if let PartnerEvent::Restored { actor_id } = event {
        data["actor_id"] = json!(actor_id.map(|id| id.hyphenated().to_string()));
    }
    let envelope = EventEnvelope::new(
        event_type,
        Some(partner.tenant_id.hyphenated().to_string()),
        data,
    );
    outbox::Model::enqueue(db, &subject, &envelope).await?;
    Ok(())
}
