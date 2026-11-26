use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_partner::{
    app::App,
    models::business_partners::{Model, PartnerChanges, PartnerKind},
};

use crate::support::new_partner::new_partner;

#[tokio::test]
#[serial]
async fn created_by_and_updated_by_follow_the_users_who_acted() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let (maker, editor, archiver) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
    let mut new = new_partner("CUS-1");
    new.actor_id = Some(maker);
    let customer = Model::create_in_tenant(db, tenant, PartnerKind::Customer, new)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(customer.created_by, Some(maker));
    assert_eq!(customer.updated_by, Some(maker));

    let edited = customer
        .apply(
            db,
            PartnerChanges {
                name: Some("PT Maju".to_string()),
                actor_id: Some(editor),
                ..PartnerChanges::default()
            },
        )
        .await
        .unwrap()
        .unwrap();
    assert_eq!(edited.created_by, Some(maker));
    assert_eq!(edited.updated_by, Some(editor));

    let archived = edited.archive(db, Some(archiver)).await.unwrap();
    assert_eq!(archived.updated_by, Some(archiver));
    let restored = archived.restore(db, None).await.unwrap().unwrap();
    assert_eq!(restored.updated_by, None);
    assert_eq!(restored.created_by, Some(maker));
}
