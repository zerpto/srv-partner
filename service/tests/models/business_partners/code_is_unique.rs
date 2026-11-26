use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_partner::{
    app::App,
    models::business_partners::{Model, PartnerError, PartnerKind},
};

use crate::support::new_partner::new_partner;

/// What decides between two requests that both passed the code check.
#[tokio::test]
#[serial]
async fn the_insert_refuses_a_taken_code_per_tenant_and_kind() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    Model::create_in_tenant(db, tenant, PartnerKind::Customer, new_partner("C-1"))
        .await
        .unwrap()
        .unwrap();
    let refused = Model::create_in_tenant(db, tenant, PartnerKind::Customer, new_partner("C-1"))
        .await
        .unwrap()
        .unwrap_err();
    assert_eq!(refused, PartnerError::CodeTaken);
    assert!(
        Model::code_taken(db, tenant, PartnerKind::Customer, "C-1", None)
            .await
            .unwrap()
    );

    // The same code is free for a vendor of the tenant, and in another tenant.
    Model::create_in_tenant(db, tenant, PartnerKind::Vendor, new_partner("C-1"))
        .await
        .unwrap()
        .unwrap();
    Model::create_in_tenant(
        db,
        Uuid::now_v7(),
        PartnerKind::Customer,
        new_partner("C-1"),
    )
    .await
    .unwrap()
    .unwrap();
}
