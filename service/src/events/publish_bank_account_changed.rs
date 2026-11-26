use sea_orm::{ConnectionTrait, DbErr};
use serde_json::json;
use uuid::Uuid;
use zerpto_core::events::{envelope::EventEnvelope, outbox};

use super::child_change::ChildChange;
use crate::models::business_partners::Model;

/// Records `bank_account.changed` in the outbox: a bank account of the vendor `partner` was
/// added, changed or removed.
///
/// Pass the **same transaction** that holds the change. The event carries ids only, never the
/// bank, the number or the holder. `actor_id` is the user who made the change, `null` when no
/// user did.
///
/// # Errors
///
/// When the insert fails.
pub async fn publish_bank_account_changed<C: ConnectionTrait>(
    db: &C,
    partner: &Model,
    bank_account_id: Uuid,
    change: ChildChange,
    actor_id: Option<Uuid>,
) -> Result<(), DbErr> {
    let data = json!({
        "tenant_id": partner.tenant_id.hyphenated().to_string(),
        "vendor_id": partner.id.hyphenated().to_string(),
        "bank_account_id": bank_account_id.hyphenated().to_string(),
        "change": change.as_str(),
        "actor_id": actor_id.map(|id| id.hyphenated().to_string()),
    });
    let envelope = EventEnvelope::new(
        "bank_account.changed".to_string(),
        Some(partner.tenant_id.hyphenated().to_string()),
        data,
    );
    outbox::Model::enqueue(db, "zerpto.partner.bank_account.changed", &envelope).await?;
    Ok(())
}
