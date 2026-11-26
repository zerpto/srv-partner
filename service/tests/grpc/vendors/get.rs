use loco_rs::testing::prelude::*;
use sea_orm::prelude::Decimal;
use serial_test::serial;
use uuid::Uuid;
use zerpto_partner::{
    app::App,
    models::business_partners::{Model, PartnerKind},
};
use zerpto_proto::partner::v1::VendorStatus;

use super::ask::status;
use crate::support::new_partner::new_partner;

#[tokio::test]
#[serial]
async fn get_vendor_says_active_archived_or_not_found() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let mut new = new_partner("V-1");
    new.credit_limit = Some(Decimal::new(5_000_000_000, 2));
    let vendor = Model::create_in_tenant(db, tenant, PartnerKind::Vendor, new)
        .await
        .unwrap()
        .unwrap();
    let customer = Model::create_in_tenant(db, tenant, PartnerKind::Customer, new_partner("C-1"))
        .await
        .unwrap()
        .unwrap();
    let (tenant_text, id) = (tenant.to_string(), vendor.id.to_string());

    let (answer, found) = status(db, &tenant_text, &id).await;
    assert_eq!(answer, VendorStatus::Active);
    let found = found.expect("the vendor");
    assert_eq!(found.vendor_id, id);
    assert_eq!(found.code, "V-1");
    assert_eq!(found.status(), VendorStatus::Active);
    assert_eq!(found.credit_limit.as_deref(), Some("50000000.00"));

    vendor.archive(db, None).await.unwrap();
    let (answer, found) = status(db, &tenant_text, &id).await;
    assert_eq!(answer, VendorStatus::Archived);
    assert_eq!(
        found.expect("still described").status(),
        VendorStatus::Archived
    );

    // Unknown, malformed, a prefixed API id, a customer's id and another
    // tenant's vendor are all not found, with no `vendor`.
    for other in [
        Uuid::now_v7().to_string(),
        "nonsense".to_string(),
        format!("vnd-{id}"),
        customer.id.to_string(),
    ] {
        let (answer, found) = status(db, &tenant_text, &other).await;
        assert_eq!(answer, VendorStatus::NotFound, "{other}");
        assert!(found.is_none());
    }
    let (answer, _) = status(db, &Uuid::now_v7().to_string(), &id).await;
    assert_eq!(answer, VendorStatus::NotFound);
}
