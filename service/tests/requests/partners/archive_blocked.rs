use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_partner::app::App;

use super::{
    add::add,
    call::call,
    kinds::{CUSTOMERS, VENDORS},
    owner::Owner,
};

/// Invoicing says documents are open: the partner stays active (`409`).
#[tokio::test]
#[serial]
async fn open_invoices_or_bills_block_archiving() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::with_open_documents(&ctx, 2);
        let token = &owner.token;
        for kind in [CUSTOMERS, VENDORS] {
            let partner = add(
                &request,
                kind,
                token,
                json!({"code": "A-1", "name": "Toko Maju"}),
            )
            .await;
            let path = format!("{}/{}", kind.path, partner["id"].as_str().unwrap());

            let (status, resp) = call(&request, "DELETE", &path, token, None, None).await;
            assert_eq!(status, 409, "{resp}");
            assert!(resp["error"]["message"].is_string());
            let (_, got) = call(&request, "GET", &path, token, None, None).await;
            assert_eq!(got["data"]["status"], "active");
        }
    })
    .await;
}
