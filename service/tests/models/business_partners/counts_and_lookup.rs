use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_partner::{
    app::App,
    models::business_partners::{Model, PartnerKind},
};

use crate::support::new_partner::new_partner;

#[tokio::test]
#[serial]
async fn counts_are_per_tenant_and_kind() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let (tenant, other) = (Uuid::now_v7(), Uuid::now_v7());
    for code in ["C-1", "C-2", "C-3"] {
        Model::create_in_tenant(db, tenant, PartnerKind::Customer, new_partner(code))
            .await
            .unwrap()
            .unwrap();
    }
    let archived = Model::create_in_tenant(db, tenant, PartnerKind::Customer, new_partner("C-4"))
        .await
        .unwrap()
        .unwrap();
    archived.archive(db, None).await.unwrap();
    Model::create_in_tenant(db, tenant, PartnerKind::Vendor, new_partner("V-1"))
        .await
        .unwrap()
        .unwrap();
    Model::create_in_tenant(db, other, PartnerKind::Customer, new_partner("C-1"))
        .await
        .unwrap()
        .unwrap();

    let counts = Model::count_by_status(db, tenant, PartnerKind::Customer)
        .await
        .unwrap();
    assert_eq!((counts.all(), counts.active, counts.archived), (4, 3, 1));
    let none = Model::count_by_status(db, Uuid::now_v7(), PartnerKind::Vendor)
        .await
        .unwrap();
    assert_eq!(none.all(), 0);
}

#[tokio::test]
#[serial]
async fn lookup_finds_the_owner_of_a_tax_id_or_code() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let mut new = new_partner("V-1");
    new.tax_id = Some("02.345.678.9-012.000".to_string());
    let vendor = Model::create_in_tenant(db, tenant, PartnerKind::Vendor, new)
        .await
        .unwrap()
        .unwrap();

    // Punctuation does not matter.
    let found = Model::find_by_tax_id(db, tenant, PartnerKind::Vendor, "023456789012000", None)
        .await
        .unwrap();
    assert_eq!(found.map(|partner| partner.id), Some(vendor.id));
    // The partner being edited does not meet itself.
    let own = Model::find_by_tax_id(
        db,
        tenant,
        PartnerKind::Vendor,
        "02.345.678.9-012.000",
        Some(vendor.id),
    )
    .await
    .unwrap();
    assert!(own.is_none());
    // Another kind and another tenant do not see it.
    let customer =
        Model::find_by_tax_id(db, tenant, PartnerKind::Customer, "023456789012000", None)
            .await
            .unwrap();
    assert!(customer.is_none());
    let foreign = Model::find_by_tax_id(
        db,
        Uuid::now_v7(),
        PartnerKind::Vendor,
        "023456789012000",
        None,
    )
    .await
    .unwrap();
    assert!(foreign.is_none());
    // No digit finds nothing.
    assert!(
        Model::find_by_tax_id(db, tenant, PartnerKind::Vendor, "-", None)
            .await
            .unwrap()
            .is_none()
    );

    let by_code = Model::find_by_code(db, tenant, PartnerKind::Vendor, "V-1", None)
        .await
        .unwrap();
    assert_eq!(by_code.map(|partner| partner.id), Some(vendor.id));
    assert!(
        Model::find_by_code(db, tenant, PartnerKind::Vendor, "v-1", None)
            .await
            .unwrap()
            .is_none()
    );
}
