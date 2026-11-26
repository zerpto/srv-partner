use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_partner::app::App;

use super::{add::add, call::call, kinds::ALL, owner::Owner};

#[tokio::test]
#[serial]
async fn restore_brings_back_an_archived_partner_only() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        for kind in ALL {
            let partner = add(
                &request,
                kind,
                token,
                json!({"code": "R-1", "name": "Toko Maju"}),
            )
            .await;
            let path = format!("{}/{}", kind.path, partner["id"].as_str().unwrap());
            let restore = format!("{path}/restore");

            let (status, _) = call(&request, "POST", &restore, token, None, None).await;
            assert_eq!(status, 409, "not archived");

            call(&request, "DELETE", &path, token, None, None).await;
            let (status, resp) = call(&request, "POST", &restore, token, None, None).await;
            assert_eq!(status, 200, "{resp}");
            assert_eq!(resp["data"]["status"], "active");
            assert_eq!(resp["data"]["code"], "R-1");

            let missing = format!(
                "{}/{}-00000000-0000-0000-0000-000000000000/restore",
                kind.path, kind.prefix
            );
            let (status, _) = call(&request, "POST", &missing, token, None, None).await;
            assert_eq!(status, 404);
        }
    })
    .await;
}
