use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_partner::app::App;

use super::{add::add, call::call, kinds::ALL, owner::Owner};

#[tokio::test]
#[serial]
async fn a_partner_takes_a_category_of_its_own_kind_and_holds_it() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let mut categories = Vec::new();
        for kind in ["customer", "vendor"] {
            let (_, resp) = call(
                &request,
                "POST",
                "/v1/partner/categories",
                token,
                Some(json!({"type": kind, "name": "Retail"})),
                None,
            )
            .await;
            categories.push(resp["data"]["id"].as_str().unwrap().to_string());
        }
        for (index, kind) in ALL.into_iter().enumerate() {
            let (own, other) = (&categories[index], &categories[1 - index]);
            for bad in [
                other.as_str(),
                "pct-00000000-0000-0000-0000-000000000000",
                "nope",
            ] {
                let (status, resp) = call(
                    &request,
                    "POST",
                    kind.path,
                    token,
                    Some(json!({"code": "C-1", "name": "Toko", "category_id": bad})),
                    None,
                )
                .await;
                assert_eq!(status, 422, "{resp}");
            }
            let partner = add(
                &request,
                kind,
                token,
                json!({"code": "C-1", "name": "Toko", "category_id": own}),
            )
            .await;
            assert_eq!(partner["category_id"], own.as_str());
            assert_eq!(partner["category_name"], "Retail");
            let list = format!("{}?category_id={own}", kind.path);
            let (_, found) = call(&request, "GET", &list, token, None, None).await;
            assert_eq!(found["meta"]["pagination"]["total_items"], 1);
            assert_eq!(found["data"][0]["category_name"], "Retail");

            // Used, even by an archived record, it cannot be deleted.
            let path = format!("{}/{}", kind.path, partner["id"].as_str().unwrap());
            let category = format!("/v1/partner/categories/{own}");
            assert_eq!(
                call(&request, "DELETE", &path, token, None, None).await.0,
                204
            );
            assert_eq!(
                call(&request, "DELETE", &category, token, None, None)
                    .await
                    .0,
                409
            );

            let (status, resp) = call(
                &request,
                "PATCH",
                &path,
                token,
                Some(json!({"category_id": null})),
                None,
            )
            .await;
            assert_eq!(status, 200, "{resp}");
            assert_eq!(resp["data"]["category_name"], Value::Null);
            assert_eq!(
                call(&request, "DELETE", &category, token, None, None)
                    .await
                    .0,
                204
            );
        }
    })
    .await;
}
