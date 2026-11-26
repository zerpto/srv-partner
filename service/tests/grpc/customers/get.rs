use loco_rs::testing::prelude::*;
use sea_orm::prelude::Decimal;
use serial_test::serial;
use uuid::Uuid;
use zerpto_partner::{
    app::App,
    models::business_partners::{Model, PartnerKind},
};
use zerpto_proto::partner::v1::CustomerStatus;

use super::ask::status;
use crate::support::new_partner::new_partner;

#[tokio::test]
#[serial]
async fn get_customer_says_active_archived_or_not_found_and_describes_it() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let mut new = new_partner("C-1");
    new.payment_terms_days = 14;
    new.credit_limit = Some(Decimal::new(5_000_000_000, 2));
    let customer = Model::create_in_tenant(db, tenant, PartnerKind::Customer, new)
        .await
        .unwrap()
        .unwrap();
    let vendor = Model::create_in_tenant(db, tenant, PartnerKind::Vendor, new_partner("V-1"))
        .await
        .unwrap()
        .unwrap();
    let (tenant_text, id) = (tenant.to_string(), customer.id.to_string());

    let (answer, found) = status(db, &tenant_text, &id).await;
    assert_eq!(answer, CustomerStatus::Active);
    let found = found.expect("the customer");
    assert_eq!(found.customer_id, id);
    assert_eq!(found.code, "C-1");
    assert_eq!(found.payment_terms_days, 14);
    assert_eq!(found.credit_limit.as_deref(), Some("50000000.00"));
    assert_eq!(found.status(), CustomerStatus::Active);

    customer.archive(db, None).await.unwrap();
    let (answer, found) = status(db, &tenant_text, &id).await;
    assert_eq!(answer, CustomerStatus::Archived);
    assert_eq!(
        found.expect("still described").status(),
        CustomerStatus::Archived
    );

    // Unknown, malformed, a prefixed API id, a vendor's id and another tenant's
    // customer are all not found, with no `customer`.
    for other in [
        Uuid::now_v7().to_string(),
        "nonsense".to_string(),
        format!("cus-{id}"),
        vendor.id.to_string(),
    ] {
        let (answer, found) = status(db, &tenant_text, &other).await;
        assert_eq!(answer, CustomerStatus::NotFound, "{other}");
        assert!(found.is_none());
    }
    let (answer, found) = status(db, &Uuid::now_v7().to_string(), &id).await;
    assert_eq!(answer, CustomerStatus::NotFound);
    assert!(found.is_none());
}
