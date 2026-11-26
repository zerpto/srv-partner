use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_core::http::nullable::Nullable;
use zerpto_partner::{
    app::App,
    models::business_partners::{Model, PartnerChanges, PartnerKind},
};

use super::events_of::events_of;
use crate::support::new_partner::new_partner;

#[tokio::test]
#[serial]
async fn updating_records_the_changed_fields_and_nothing_when_nothing_changed() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let mut new = new_partner("CUS-1");
    new.email = Some("a@b.co".to_string());
    let customer = Model::create_in_tenant(db, tenant, PartnerKind::Customer, new)
        .await
        .unwrap()
        .unwrap();

    let updated = customer
        .apply(
            db,
            PartnerChanges {
                name: Some("PT Maju".to_string()),
                email: Nullable::Null,
                payment_terms_days: Some(45),
                ..PartnerChanges::default()
            },
        )
        .await
        .unwrap()
        .unwrap();
    assert_eq!(updated.email, None);

    // The same values again: no second event.
    updated
        .apply(
            db,
            PartnerChanges {
                name: Some("PT Maju".to_string()),
                ..PartnerChanges::default()
            },
        )
        .await
        .unwrap()
        .unwrap();

    let events = events_of(db, tenant).await;
    assert_eq!(events.len(), 2, "{events:?}");
    let (subject, payload) = &events[1];
    assert_eq!(subject, "zerpto.partner.customer.updated");
    assert_eq!(payload["data"]["name"], "PT Maju");
    assert_eq!(payload["data"]["payment_terms_days"], 45);
    assert_eq!(
        payload["data"]["changed_fields"],
        serde_json::json!(["name", "email", "payment_terms_days"])
    );
}
