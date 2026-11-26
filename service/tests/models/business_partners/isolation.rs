use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_partner::{
    app::App,
    models::business_partners::{Filter, Model, PartnerKind, Sort},
};

use crate::support::new_partner::new_partner;

#[tokio::test]
#[serial]
async fn a_partner_is_seen_only_by_its_tenant_and_kind() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let (tenant, other) = (Uuid::now_v7(), Uuid::now_v7());
    let customer = Model::create_in_tenant(db, tenant, PartnerKind::Customer, new_partner("C-1"))
        .await
        .unwrap()
        .unwrap();

    let found = Model::find_in_tenant(db, tenant, PartnerKind::Customer, customer.id)
        .await
        .unwrap();
    assert_eq!(found.map(|partner| partner.id), Some(customer.id));
    // Another tenant, or the other kind, does not see it.
    assert!(
        Model::find_in_tenant(db, other, PartnerKind::Customer, customer.id)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        Model::find_in_tenant(db, tenant, PartnerKind::Vendor, customer.id)
            .await
            .unwrap()
            .is_none()
    );

    let pagination = loco_rs::model::query::PaginationQuery {
        page_size: 25,
        page: 1,
    };
    let list = |tenant, kind| {
        let pagination = &pagination;
        async move {
            Model::list_for_tenant(
                db,
                tenant,
                kind,
                &Filter::default(),
                Sort::default(),
                pagination,
            )
            .await
            .unwrap()
            .page
            .len()
        }
    };
    assert_eq!(list(tenant, PartnerKind::Customer).await, 1);
    assert_eq!(list(tenant, PartnerKind::Vendor).await, 0);
    assert_eq!(list(other, PartnerKind::Customer).await, 0);
}
