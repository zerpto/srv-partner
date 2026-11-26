use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_partner::app::App;

use super::kinds::ALL;

#[tokio::test]
#[serial]
async fn every_endpoint_needs_a_token() {
    request::<App, _, _>(|request, _ctx| async move {
        for kind in ALL {
            let one = format!(
                "{}/{}-00000000-0000-0000-0000-000000000000",
                kind.path, kind.prefix
            );
            assert_eq!(request.get(kind.path).await.status_code(), 401);
            assert_eq!(
                request.post(kind.path).json(&json!({})).await.status_code(),
                401
            );
            assert_eq!(request.get(&one).await.status_code(), 401);
            assert_eq!(
                request.patch(&one).json(&json!({})).await.status_code(),
                401
            );
            assert_eq!(request.delete(&one).await.status_code(), 401);
            let restore = format!("{one}/restore");
            assert_eq!(request.post(&restore).await.status_code(), 401);
            let contacts = format!("{one}/contacts");
            assert_eq!(request.get(&contacts).await.status_code(), 401);
        }
        let accounts = "/v1/partner/vendors/vnd-00000000-0000-0000-0000-000000000000/bank-accounts";
        assert_eq!(request.get(accounts).await.status_code(), 401);
        let categories = "/v1/partner/categories";
        assert_eq!(request.get(categories).await.status_code(), 401);
    })
    .await;
}
