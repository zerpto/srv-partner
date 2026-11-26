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

/// A code is unique per tenant and kind, and a customer's id is no vendor's.
#[tokio::test]
#[serial]
async fn customers_and_vendors_do_not_mix() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let customer = add(
            &request,
            CUSTOMERS,
            token,
            json!({"code": "S-1", "name": "Satu"}),
        )
        .await;
        // The same code is free for a vendor.
        let vendor = add(
            &request,
            VENDORS,
            token,
            json!({"code": "S-1", "name": "Satu"}),
        )
        .await;
        assert_ne!(customer["id"], vendor["id"]);

        // Each list holds its own kind only.
        for kind in [CUSTOMERS, VENDORS] {
            let (_, list) = call(&request, "GET", kind.path, token, None, None).await;
            assert_eq!(list["meta"]["pagination"]["total_items"], 1);
            // The other kind's id, under this path, is unknown.
            let foreign = if kind.prefix == "cus" {
                &vendor
            } else {
                &customer
            };
            let path = format!("{}/{}", kind.path, foreign["id"].as_str().unwrap());
            for method in ["GET", "DELETE"] {
                let (status, _) = call(&request, method, &path, token, None, None).await;
                assert_eq!(status, 404, "{method} {path}");
            }
            let (status, _) = call(
                &request,
                "PATCH",
                &path,
                token,
                Some(json!({"name": "Dua"})),
                None,
            )
            .await;
            assert_eq!(status, 404);
        }
    })
    .await;
}
