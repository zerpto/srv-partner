use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_partner::app::App;

use super::{call::call, kinds::ALL, owner::Owner};

#[tokio::test]
#[serial]
async fn the_same_idempotency_key_creates_one_partner() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        for kind in ALL {
            let body = json!({"code": "K-1", "name": "Toko Maju"});
            let (_, first) = call(
                &request,
                "POST",
                kind.path,
                &owner.token,
                Some(body.clone()),
                Some("k-1"),
            )
            .await;
            let (status, again) = call(
                &request,
                "POST",
                kind.path,
                &owner.token,
                Some(body),
                Some("k-1"),
            )
            .await;
            assert_eq!(status, 201, "{again}");
            assert_eq!(again["data"]["id"], first["data"]["id"]);
            let (_, list) = call(&request, "GET", kind.path, &owner.token, None, None).await;
            assert_eq!(list["meta"]["pagination"]["total_items"], 1);
        }
    })
    .await;
}
