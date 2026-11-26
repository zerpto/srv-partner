use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_partner::app::App;

use super::{add::add, call::call, kinds::ALL, owner::Owner};

#[tokio::test]
#[serial]
async fn lookup_names_the_owner_of_a_tax_id_or_code() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        for kind in ALL {
            let partner = add(
                &request,
                kind,
                token,
                json!({"code": "A-1", "name": "Toko Maju", "tax_id": "02.345.678.9-012.000"}),
            )
            .await;
            let id = partner["id"].as_str().unwrap();
            // The caller is a signed-in user: both are recorded.
            assert!(partner["created_by"].as_str().unwrap().starts_with("usr-"));
            assert_eq!(partner["created_by"], partner["updated_by"]);

            let path = format!("{}/lookup?tax_id=023456789012000&code=A-1", kind.path);
            let (status, found) = call(&request, "GET", &path, token, None, None).await;
            assert_eq!(status, 200);
            assert_eq!(found["data"]["tax_id"]["name"], "Toko Maju");
            assert_eq!(found["data"]["tax_id"]["id"], id);
            assert_eq!(found["data"]["code"]["id"], id);

            // Only the value asked is answered; an unused one is null.
            let path = format!("{}/lookup?code=NOPE", kind.path);
            let (status, found) = call(&request, "GET", &path, token, None, None).await;
            assert_eq!(status, 200);
            assert!(found["data"]["code"].is_null());
            assert!(found["data"]["tax_id"].is_null());

            // The partner being edited does not meet itself.
            let path = format!("{}/lookup?code=A-1&exclude_id={id}", kind.path);
            let (_, found) = call(&request, "GET", &path, token, None, None).await;
            assert!(found["data"]["code"].is_null());

            for query in ["", "tax_id=%20", "code=A-1&exclude_id=bogus"] {
                let path = format!("{}/lookup?{query}", kind.path);
                let (status, resp) = call(&request, "GET", &path, token, None, None).await;
                assert_eq!(status, 400, "{query}");
                assert!(resp["error"]["message"].is_string());
            }
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn list_meta_counts_ignore_the_filters() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        for kind in ALL {
            add(
                &request,
                kind,
                token,
                json!({"code": "A-1", "name": "Toko Maju"}),
            )
            .await;
            let gone = add(
                &request,
                kind,
                token,
                json!({"code": "B-2", "name": "Sumber"}),
            )
            .await;
            let path = format!("{}/{}", kind.path, gone["id"].as_str().unwrap());
            let (status, _) = call(&request, "DELETE", &path, token, None, None).await;
            assert_eq!(status, 204);

            let path = format!("{}?status=active&q=maju&per_page=1", kind.path);
            let (status, list) = call(&request, "GET", &path, token, None, None).await;
            assert_eq!(status, 200);
            assert_eq!(
                list["meta"]["counts"],
                json!({"all": 2, "active": 1, "archived": 1})
            );
        }
    })
    .await;
}
