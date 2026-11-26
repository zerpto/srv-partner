use loco_rs::testing::prelude::*;
use serial_test::serial;
use tonic::Code;
use uuid::Uuid;
use zerpto_partner::app::App;

use super::ask::batch;

#[tokio::test]
#[serial]
async fn more_than_100_ids_are_refused() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7().to_string();
    let ids: Vec<String> = (0..101).map(|_| Uuid::now_v7().to_string()).collect();

    let status = batch(db, &tenant, &ids).await.expect_err("too many");
    assert_eq!(status.code(), Code::InvalidArgument);
    assert!(batch(db, &tenant, &ids[..100]).await.is_ok());
}
