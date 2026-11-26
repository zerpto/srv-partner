use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_partner::{
    app::App,
    models::business_partners::{Model, PartnerKind, PartnerStatus},
};

use crate::support::new_partner::new_partner;

#[tokio::test]
#[serial]
async fn archiving_changes_the_status_once_and_keeps_the_record() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let partner = Model::create_in_tenant(db, tenant, PartnerKind::Vendor, new_partner("V-1"))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(partner.status, PartnerStatus::Active.as_str());

    let archived = partner.clone().archive(db, None).await.unwrap();
    assert_eq!(archived.status, PartnerStatus::Archived.as_str());
    assert_eq!(archived.id, partner.id);
    assert_eq!(archived.code, "V-1");

    // Archiving again changes nothing, and the code stays taken.
    let again = archived.clone().archive(db, None).await.unwrap();
    assert_eq!(again.status, PartnerStatus::Archived.as_str());
    let stored = Model::find_in_tenant(db, tenant, PartnerKind::Vendor, partner.id)
        .await
        .unwrap()
        .expect("still there");
    assert_eq!(stored.status, PartnerStatus::Archived.as_str());
    assert!(
        Model::code_taken(db, tenant, PartnerKind::Vendor, "V-1", None)
            .await
            .unwrap()
    );
}
