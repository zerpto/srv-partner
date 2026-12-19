use serde_json::json;
use uuid::Uuid;
use zerpto_core::events::envelope::EventEnvelope;

/// What partner is called in IAM's events.
pub const PARTNER: &str = "@zerpto/partner";

/// An `extension.enabled` event as IAM publishes it, plus a field this service does not know.
pub fn enabled(tenant: Uuid, extension_key: &str, cause: &str) -> EventEnvelope {
    EventEnvelope::new(
        "extension.enabled",
        Some(tenant.to_string()),
        json!({
            "extension_key": extension_key,
            "extension_id": Uuid::now_v7().to_string(),
            "enabled_at": "2026-12-19T10:00:00Z",
            "cause": cause,
            "a_future_field": { "anything": 1 },
        }),
    )
}
