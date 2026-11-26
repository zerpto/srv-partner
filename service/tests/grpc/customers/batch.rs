use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_partner::{
    app::App,
    models::business_partners::{Model, PartnerKind},
};
use zerpto_proto::partner::v1::CustomerStatus;

use super::ask::batch;
use crate::support::new_partner::new_partner;

#[tokio::test]
#[serial]
async fn batch_returns_details_archived_included_and_lists_the_rest() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let mut new = new_partner("C-1");
    new.email = Some("a@b.co".to_string());
    new.tax_id = Some("012345678901234".to_string());
    new.payment_terms_days = 14;
    let active = Model::create_in_tenant(db, tenant, PartnerKind::Customer, new)
        .await
        .unwrap()
        .unwrap();
    let archived = Model::create_in_tenant(db, tenant, PartnerKind::Customer, new_partner("C-2"))
        .await
        .unwrap()
        .unwrap();
    archived.clone().archive(db, None).await.unwrap();
    let vendor = Model::create_in_tenant(db, tenant, PartnerKind::Vendor, new_partner("V-1"))
        .await
        .unwrap()
        .unwrap();
    let unknown = Uuid::now_v7().to_string();

    let ids = vec![
        active.id.to_string(),
        active.id.to_string(), // a duplicate is answered once
        archived.id.to_string(),
        vendor.id.to_string(),
        unknown.clone(),
        unknown.clone(),
        "nonsense".to_string(),
    ];
    let response = batch(db, &tenant.to_string(), &ids).await.unwrap();

    assert_eq!(response.customers.len(), 2);
    let found = response
        .customers
        .iter()
        .find(|customer| customer.customer_id == active.id.to_string())
        .expect("the active customer");
    assert_eq!(found.code, "C-1");
    assert_eq!(found.email.as_deref(), Some("a@b.co"));
    assert_eq!(found.phone, None);
    assert_eq!(found.tax_id.as_deref(), Some("012345678901234"));
    assert_eq!(found.payment_terms_days, 14);
    assert_eq!(found.status(), CustomerStatus::Active);
    assert!(found.address.is_none());
    assert!(found.created_at.is_some() && found.updated_at.is_some());
    let archived_found = response
        .customers
        .iter()
        .find(|customer| customer.customer_id == archived.id.to_string())
        .expect("the archived customer");
    assert_eq!(archived_found.status(), CustomerStatus::Archived);

    let mut not_found = response.not_found_ids.clone();
    not_found.sort();
    let mut expected = vec![vendor.id.to_string(), unknown, "nonsense".to_string()];
    expected.sort();
    assert_eq!(not_found, expected);

    // Another tenant finds none of them; an empty request answers empty.
    let other = batch(db, &Uuid::now_v7().to_string(), &ids).await.unwrap();
    assert!(other.customers.is_empty());
    assert_eq!(other.not_found_ids.len(), 5, "{:?}", other.not_found_ids);
    let empty = batch(db, &tenant.to_string(), &[]).await.unwrap();
    assert!(empty.customers.is_empty() && empty.not_found_ids.is_empty());
}
