use loco_rs::{prelude::*, testing::prelude::boot_test};
use serial_test::serial;
use uuid::Uuid;
use zerpto_core::events::{consumer::EventHandler, envelope::EventEnvelope};
use zerpto_partner::{app::App, events::ExtensionEnabledHandler, models::partner_categories};

use super::support::enabled;

/// Another extension being enabled, or another kind of event, seeds nothing.
#[tokio::test]
#[serial]
async fn other_extensions_and_events_are_ignored() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let tenant = Uuid::now_v7();

    for key in ["@zerpto/inventory", "@acme/partner", "partner"] {
        ExtensionEnabledHandler
            .handle(ctx, enabled(tenant, key, "enabled"))
            .await
            .unwrap();
    }
    let other_type = EventEnvelope::new(
        "extension.disabled",
        Some(tenant.to_string()),
        serde_json::json!({ "extension_key": "@zerpto/partner" }),
    );
    ExtensionEnabledHandler
        .handle(ctx, other_type)
        .await
        .unwrap();

    let count = partner_categories::Entity::find()
        .filter(partner_categories::Column::TenantId.eq(tenant))
        .count(&ctx.db)
        .await
        .unwrap();
    assert_eq!(count, 0);
}
