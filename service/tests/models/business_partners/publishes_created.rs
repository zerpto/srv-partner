use loco_rs::testing::prelude::*;
use serde_json::json;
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
async fn creating_records_the_event_as_the_contract_says() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();

    let mut new = new_partner("CUS-0007");
    new.tax_id = Some("01.234.567.8-423.000".to_string());
    new.payment_terms_days = 14;
    let customer = Model::create_in_tenant(db, tenant, PartnerKind::Customer, new)
        .await
        .unwrap()
        .unwrap();
    // `tax_id` is always there, null when none is recorded.
    let vendor = Model::create_in_tenant(db, tenant, PartnerKind::Vendor, new_partner("VND-1"))
        .await
        .unwrap()
        .unwrap();
    // A refused partner records nothing.
    Model::create_in_tenant(db, tenant, PartnerKind::Vendor, new_partner("VND-1"))
        .await
        .unwrap()
        .unwrap_err();

    let events = events_of(db, tenant).await;
    assert_eq!(events.len(), 2, "{events:?}");
    let (subject, payload) = &events[0];
    assert_eq!(subject, "zerpto.partner.customer.created");
    assert_eq!(payload["type"], "customer.created");
    assert_eq!(payload["tenant_id"], tenant.to_string());
    assert_eq!(
        payload["data"],
        json!({
            "tenant_id": tenant.to_string(),
            "customer_id": customer.id.to_string(),
            "code": "CUS-0007",
            "name": "Toko CUS-0007",
            "status": "active",
            "payment_terms_days": 14,
            "tax_id": "01.234.567.8-423.000",
        })
    );
    let (subject, payload) = &events[1];
    assert_eq!(subject, "zerpto.partner.vendor.created");
    assert_eq!(payload["data"]["vendor_id"], vendor.id.to_string());
    assert!(payload["data"].get("customer_id").is_none());
    assert!(payload["data"]["tax_id"].is_null());
}
