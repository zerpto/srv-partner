use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_partner::{
    app::App,
    models::business_partners::{Model, PartnerError, PartnerKind},
};

use super::events_of::events_of;
use crate::support::new_partner::new_partner;

#[tokio::test]
#[serial]
async fn restoring_records_restored_with_the_actor_once() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let (tenant, actor) = (Uuid::now_v7(), Uuid::now_v7());
    let vendor = Model::create_in_tenant(db, tenant, PartnerKind::Vendor, new_partner("VND-1"))
        .await
        .unwrap()
        .unwrap();

    let restored = vendor
        .archive(db, None)
        .await
        .unwrap()
        .restore(db, Some(actor))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(restored.status, "active");
    // Not archived: refused, and nothing is published.
    let refused = restored.restore(db, None).await.unwrap().unwrap_err();
    assert_eq!(refused, PartnerError::NotArchived);

    let events = events_of(db, tenant).await;
    assert_eq!(events.len(), 3, "{events:?}");
    let (subject, payload) = &events[2];
    assert_eq!(subject, "zerpto.partner.vendor.restored");
    assert_eq!(payload["data"]["status"], "active");
    assert_eq!(payload["data"]["actor_id"], actor.to_string());
}
