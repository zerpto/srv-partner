use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_partner::app::App;

use super::{add::add, call::call, kinds::ALL, owner::Owner};

fn codes(list: &Value) -> Vec<String> {
    list["data"]
        .as_array()
        .unwrap()
        .iter()
        .map(|partner| partner["code"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
#[serial]
async fn list_filters_searches_sorts_and_pages() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        for kind in ALL {
            let b = add(
                &request,
                kind,
                token,
                json!({"code": "B-2", "name": "Sumber Makmur"}),
            )
            .await;
            add(
                &request,
                kind,
                token,
                json!({"code": "C-3", "name": "Abadi Jaya"}),
            )
            .await;
            add(
                &request,
                kind,
                token,
                json!({"code": "A-1", "name": "Toko Maju"}),
            )
            .await;
            let path = format!("{}/{}", kind.path, b["id"].as_str().unwrap());
            let (status, _) = call(&request, "DELETE", &path, token, None, None).await;
            assert_eq!(status, 204);

            let get = |query: &str| {
                let path = if query.is_empty() {
                    kind.path.to_string()
                } else {
                    format!("{}?{query}", kind.path)
                };
                let (request, token) = (&request, token);
                async move { call(request, "GET", &path, token, None, None).await }
            };

            // Archived ones are listed, in code order.
            let (status, list) = get("").await;
            assert_eq!(status, 200);
            assert_eq!(codes(&list), ["A-1", "B-2", "C-3"]);
            assert_eq!(list["meta"]["pagination"]["total_items"], 3);
            assert_eq!(list["meta"]["pagination"]["per_page"], 25);

            for (query, expected) in [
                ("status=archived", vec!["B-2"]),
                ("status=active", vec!["A-1", "C-3"]),
                // Part of the code or the name, ignoring case.
                ("q=MAKMUR", vec!["B-2"]),
                ("q=c-3", vec!["C-3"]),
                ("q=%20", vec!["A-1", "B-2", "C-3"]),
                ("sort=name", vec!["C-3", "B-2", "A-1"]),
                ("sort=-code&per_page=2&page=2", vec!["A-1"]),
                ("created_after=2999-01-01T00:00:00Z", vec![]),
                (
                    "created_before=2999-01-01T00:00:00Z",
                    vec!["A-1", "B-2", "C-3"],
                ),
            ] {
                let (status, list) = get(query).await;
                assert_eq!(status, 200, "{query}");
                assert_eq!(codes(&list), expected, "{query}");
            }

            for query in [
                "status=gone",
                "sort=bogus",
                "created_after=yesterday",
                "created_before=yesterday",
                "per_page=500",
                "page=0",
            ] {
                let (status, resp) = get(query).await;
                assert_eq!(status, 400, "{query}");
                assert!(resp["error"]["message"].is_string());
            }
        }
    })
    .await;
}
