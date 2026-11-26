use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_partner::app::App;

use super::{call::call, owner::Owner};

#[tokio::test]
#[serial]
async fn categories_are_created_listed_renamed_and_deleted() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let base = "/v1/partner/categories";
        let create = |kind: &str, name: &str, key: Option<&'static str>| {
            let request = &request;
            let body = json!({"type": kind, "name": name});
            async move { call(request, "POST", base, token, Some(body), key).await }
        };

        let (status, retail) = create("customer", " Retail ", Some("c-1")).await;
        assert_eq!(status, 201, "{retail}");
        assert_eq!(retail["data"]["name"], "Retail");
        assert_eq!(retail["data"]["type"], "customer");
        assert!(retail["data"]["id"].as_str().unwrap().starts_with("pct-"));
        let (status, again) = create("customer", " Retail ", Some("c-1")).await;
        assert_eq!(status, 201);
        assert_eq!(again["data"]["id"], retail["data"]["id"]);

        // A name is taken per type, whatever its case.
        assert_eq!(create("customer", "retail", None).await.0, 409);
        assert_eq!(create("vendor", "Retail", None).await.0, 201);
        assert_eq!(create("customer", "Agents", None).await.0, 201);
        assert_eq!(create("partner", "X", None).await.0, 422);
        assert_eq!(create("customer", " ", None).await.0, 422);
        assert_eq!(create("customer", &"x".repeat(101), None).await.0, 422);

        let path = format!("{base}?type=customer");
        let (_, list) = call(&request, "GET", &path, token, None, None).await;
        assert_eq!(list["data"][0]["name"], "Agents");
        assert_eq!(list["data"][1]["name"], "Retail");
        assert_eq!(list["meta"]["pagination"]["total_items"], 2);
        let path = format!("{base}?q=RET");
        let (_, list) = call(&request, "GET", &path, token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 2);
        let path = format!("{base}?type=other");
        assert_eq!(call(&request, "GET", &path, token, None, None).await.0, 400);

        let path = format!("{base}/{}", retail["data"]["id"].as_str().unwrap());
        let rename = |name: &str| {
            let (request, path) = (&request, path.clone());
            let body = json!({"name": name});
            async move { call(request, "PATCH", &path, token, Some(body), None).await }
        };
        assert_eq!(rename("Agents").await.0, 409);
        let (status, renamed) = rename("RETAIL").await;
        assert_eq!(status, 200, "{renamed}");
        assert_eq!(renamed["data"]["name"], "RETAIL");

        let (status, body) = call(&request, "DELETE", &path, token, None, None).await;
        assert_eq!((status, body), (204, Value::Null));
        assert_eq!(call(&request, "GET", &path, token, None, None).await.0, 404);
    })
    .await;
}
