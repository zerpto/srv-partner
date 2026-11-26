use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_partner::{
    app::App,
    models::business_partners::{Model, PartnerKind},
};

use super::events_of::events_of;
use crate::support::new_partner::new_partner;

#[tokio::test]
#[serial]
async fn archiving_records_archived_once_and_never_updated() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let vendor = Model::create_in_tenant(db, tenant, PartnerKind::Vendor, new_partner("VND-1"))
        .await
        .unwrap()
        .unwrap();

    let archived = vendor.archive(db, None).await.unwrap();
    // Archiving an archived vendor is not a transition: nothing is published.
    archived.archive(db, None).await.unwrap();

    let subjects: Vec<String> = events_of(db, tenant)
        .await
        .into_iter()
        .map(|(subject, _)| subject)
        .collect();
    assert_eq!(
        subjects,
        [
            "zerpto.partner.vendor.created",
            "zerpto.partner.vendor.archived"
        ]
    );
    let events = events_of(db, tenant).await;
    let data = &events[1].1["data"];
    assert_eq!(data["status"], "archived");
    assert!(data.get("changed_fields").is_none());
}
