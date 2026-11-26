use sea_orm::DatabaseConnection;
use serde_json::Value;
use uuid::Uuid;
use zerpto_core::events::outbox;

/// The `(subject, payload)` of the events recorded for `tenant`, oldest first.
pub async fn events_of(db: &DatabaseConnection, tenant: Uuid) -> Vec<(String, Value)> {
    outbox::Model::pending(db, 10_000)
        .await
        .unwrap()
        .into_iter()
        .filter(|event| event.payload["tenant_id"] == tenant.to_string())
        .map(|event| (event.subject, event.payload))
        .collect()
}
