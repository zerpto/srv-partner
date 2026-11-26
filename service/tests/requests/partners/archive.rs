use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_partner::app::App;

use super::{add::add, call::call, kinds::ALL, owner::Owner};

#[tokio::test]
#[serial]
async fn archive_keeps_the_partner() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        for kind in ALL {
            let partner = add(
                &request,
                kind,
                token,
                json!({"code": "A-1", "name": "Toko Maju"}),
            )
            .await;
            let path = format!("{}/{}", kind.path, partner["id"].as_str().unwrap());

            let (status, body) = call(&request, "DELETE", &path, token, None, None).await;
            assert_eq!(status, 204);
            assert_eq!(body, Value::Null);
            // Archiving again is a no-op.
            let (status, _) = call(&request, "DELETE", &path, token, None, None).await;
            assert_eq!(status, 204);

            // Still readable and listed, marked archived; its code stays taken.
            let (_, got) = call(&request, "GET", &path, token, None, None).await;
            assert_eq!(got["data"]["status"], "archived");
            let (_, list) = call(&request, "GET", kind.path, token, None, None).await;
            assert_eq!(list["meta"]["pagination"]["total_items"], 1);
            let (status, _) = call(
                &request,
                "POST",
                kind.path,
                token,
                Some(json!({"code": "A-1", "name": "Toko Baru"})),
                None,
            )
            .await;
            assert_eq!(status, 409);
            // An archived partner can still be edited, and stays archived.
            let (status, resp) = call(
                &request,
                "PATCH",
                &path,
                token,
                Some(json!({"name": "Toko Lama"})),
                None,
            )
            .await;
            assert_eq!(status, 200);
            assert_eq!(resp["data"]["status"], "archived");

            let (status, _) = call(
                &request,
                "DELETE",
                &format!("{}/nonsense", kind.path),
                token,
                None,
                None,
            )
            .await;
            assert_eq!(status, 404);
        }
    })
    .await;
}
