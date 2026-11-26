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
async fn find_many_returns_archived_ones_and_leaves_out_other_kinds_and_tenants() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let active = Model::create_in_tenant(db, tenant, PartnerKind::Customer, new_partner("C-1"))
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
    let foreign = Model::create_in_tenant(
        db,
        Uuid::now_v7(),
        PartnerKind::Customer,
        new_partner("C-1"),
    )
    .await
    .unwrap()
    .unwrap();

    let mut found: Vec<Uuid> = Model::find_many_in_tenant(
        db,
        tenant,
        PartnerKind::Customer,
        vec![
            active.id,
            archived.id,
            vendor.id,
            foreign.id,
            Uuid::now_v7(),
        ],
    )
    .await
    .unwrap()
    .into_iter()
    .map(|partner| partner.id)
    .collect();
    found.sort();
    let mut expected = vec![active.id, archived.id];
    expected.sort();
    assert_eq!(found, expected);
}
