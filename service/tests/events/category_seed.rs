use loco_rs::{prelude::*, testing::prelude::boot_test};
use serial_test::serial;
use uuid::Uuid;
use zerpto_core::events::consumer::EventHandler;
use zerpto_partner::{
    app::App,
    data::DEFAULT_CATEGORIES,
    events::{subscriptions::subscriptions, ExtensionEnabledHandler},
    models::{
        business_partners::PartnerKind,
        partner_categories::{self, Model},
    },
};

use super::support::{enabled, PARTNER};

async fn names(db: &DatabaseConnection, tenant: Uuid) -> Vec<(String, String)> {
    let mut rows: Vec<_> = partner_categories::Entity::find()
        .filter(partner_categories::Column::TenantId.eq(tenant))
        .all(db)
        .await
        .unwrap()
        .into_iter()
        .map(|c| (c.kind, c.name))
        .collect();
    rows.sort();
    rows
}

/// Partner being enabled, whatever the cause, gives the tenant the defaults, and only that tenant.
#[tokio::test]
#[serial]
async fn enabling_partner_seeds_the_default_categories() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let bystander = Uuid::now_v7();
    for cause in ["enabled", "dependency", "tenant_created"] {
        let tenant = Uuid::now_v7();
        ExtensionEnabledHandler
            .handle(ctx, enabled(tenant, PARTNER, cause))
            .await
            .unwrap();
        let rows = names(&ctx.db, tenant).await;
        assert_eq!(rows.len(), DEFAULT_CATEGORIES.len(), "cause {cause}");
        assert!(rows.contains(&("customer".to_string(), "Wholesale/Distributor".to_string())));
        assert!(rows.contains(&("vendor".to_string(), "Office & supplies".to_string())));
    }
    assert!(names(&ctx.db, bystander).await.is_empty());
}

/// A redelivery seeds nothing more.
#[tokio::test]
#[serial]
async fn a_second_delivery_does_nothing() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let tenant = Uuid::now_v7();
    let event = enabled(tenant, PARTNER, "enabled");

    ExtensionEnabledHandler
        .handle(ctx, event.clone())
        .await
        .unwrap();
    ExtensionEnabledHandler.handle(ctx, event).await.unwrap();

    assert_eq!(names(&ctx.db, tenant).await.len(), DEFAULT_CATEGORIES.len());
}

/// A category of the same kind and name (any case) is kept and skipped; the rest is added. The
/// same name of the other kind does not count.
#[tokio::test]
#[serial]
async fn a_category_the_tenant_already_has_is_skipped() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let tenant = Uuid::now_v7();
    Model::create_in_tenant(&ctx.db, tenant, PartnerKind::Customer, "RETAIL".to_string())
        .await
        .unwrap()
        .unwrap();
    Model::create_in_tenant(&ctx.db, tenant, PartnerKind::Vendor, "Retail".to_string())
        .await
        .unwrap()
        .unwrap();

    ExtensionEnabledHandler
        .handle(ctx, enabled(tenant, PARTNER, "enabled"))
        .await
        .unwrap();

    let rows = names(&ctx.db, tenant).await;
    // 13 defaults, one skipped, plus the vendor "Retail" of the tenant.
    assert_eq!(rows.len(), DEFAULT_CATEGORIES.len() + 1);
    assert!(rows.contains(&("customer".to_string(), "RETAIL".to_string())));
    assert!(!rows.contains(&("customer".to_string(), "Retail".to_string())));
}

/// A category deleted after the seed is not brought back by a later event.
#[tokio::test]
#[serial]
async fn a_deleted_seeded_category_is_not_recreated() {
    let boot = boot_test::<App>().await.unwrap();
    let ctx = &boot.app_context;
    let tenant = Uuid::now_v7();
    ExtensionEnabledHandler
        .handle(ctx, enabled(tenant, PARTNER, "enabled"))
        .await
        .unwrap();

    partner_categories::Entity::delete_many()
        .filter(partner_categories::Column::TenantId.eq(tenant))
        .filter(partner_categories::Column::Name.eq("Government"))
        .exec(&ctx.db)
        .await
        .unwrap();
    // Disabled and enabled again: a new event id for the same tenant.
    ExtensionEnabledHandler
        .handle(ctx, enabled(tenant, PARTNER, "enabled"))
        .await
        .unwrap();

    let rows = names(&ctx.db, tenant).await;
    assert_eq!(rows.len(), DEFAULT_CATEGORIES.len() - 1);
    assert!(!rows.contains(&("customer".to_string(), "Government".to_string())));
}

/// The subscription listens to IAM's stream and subject.
#[test]
fn the_subscription_names_iams_stream_and_subject() {
    let subs = subscriptions();
    assert_eq!(subs.len(), 1);
    assert_eq!(subs[0].stream, "IAM");
    assert_eq!(subs[0].durable, "partner-extension-enabled");
    assert_eq!(subs[0].filter_subject, "zerpto.iam.extension.enabled");
}
