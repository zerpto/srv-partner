use sea_orm::{ConnectionTrait, DbErr};
use serde_json::json;
use uuid::Uuid;
use zerpto_core::events::{envelope::EventEnvelope, outbox};

use super::child_change::ChildChange;
use crate::models::business_partners::{Model, PartnerKind};

/// Records `contact.changed` in the outbox: a contact of `partner` was added, changed or removed.
///
/// Pass the **same transaction** that holds the change. The event carries ids only, no name,
/// email or phone. `actor_id` is the user who made the change, `null` when no user did.
///
/// # Errors
///
/// When the insert fails.
pub async fn publish_contact_changed<C: ConnectionTrait>(
    db: &C,
    partner: &Model,
    contact_id: Uuid,
    change: ChildChange,
    actor_id: Option<Uuid>,
) -> Result<(), DbErr> {
    let kind = PartnerKind::parse(&partner.kind).unwrap_or(PartnerKind::Customer);
    let data = json!({
        "tenant_id": partner.tenant_id.hyphenated().to_string(),
        "partner_kind": kind.as_str(),
        "partner_id": partner.id.hyphenated().to_string(),
        "contact_id": contact_id.hyphenated().to_string(),
        "change": change.as_str(),
        "actor_id": actor_id.map(|id| id.hyphenated().to_string()),
    });
    let envelope = EventEnvelope::new(
        "contact.changed".to_string(),
        Some(partner.tenant_id.hyphenated().to_string()),
        data,
    );
    outbox::Model::enqueue(db, "zerpto.partner.contact.changed", &envelope).await?;
    Ok(())
}
