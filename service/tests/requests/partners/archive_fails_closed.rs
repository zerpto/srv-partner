use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_partner::app::App;

use super::{add::add, call::call, kinds::ALL, owner::Owner};

/// Invoicing is configured but does not answer: nothing is archived (`503`).
#[tokio::test]
#[serial]
async fn archiving_fails_closed_when_invoicing_is_down() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::without_invoicing(&ctx);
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

            let (status, _) = call(&request, "DELETE", &path, token, None, None).await;
            assert_eq!(status, 503);
            let (_, got) = call(&request, "GET", &path, token, None, None).await;
            assert_eq!(got["data"]["status"], "active");
        }
    })
    .await;
}
