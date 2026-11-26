use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_partner::app::App;

use super::{add::add, call::call, kinds::ALL};
use crate::requests::support::{token_for, AuthorizationStub, InvoicingStub, RegionsStub};

#[tokio::test]
#[serial]
async fn a_credit_limit_needs_its_own_permission() {
    request::<App, _, _>(|request, ctx| async move {
        let (_regions, _invoicing) = (RegionsStub::start(), InvoicingStub::start(0));
        let (finance, clerk, tenant) = (Uuid::now_v7(), Uuid::now_v7(), Uuid::now_v7());
        let _authorization = AuthorizationStub::start(&[
            (
                finance,
                &[
                    "zerpto.partner.customers.manage",
                    "zerpto.partner.vendors.manage",
                    "zerpto.partner.credit-limits.manage",
                ][..],
            ),
            (
                clerk,
                &[
                    "zerpto.partner.customers.manage",
                    "zerpto.partner.vendors.manage",
                ][..],
            ),
        ]);
        let finance = token_for(&ctx, finance, tenant);
        let clerk = token_for(&ctx, clerk, tenant);

        for kind in ALL {
            let body = json!({"code": "L-1", "name": "Toko", "credit_limit": "1000"});
            let (status, _) = call(
                &request,
                "POST",
                kind.path,
                &clerk,
                Some(body.clone()),
                None,
            )
            .await;
            assert_eq!(status, 403);
            let partner = add(&request, kind, &finance, body).await;
            assert_eq!(partner["credit_limit"], "1000.00");
            let path = format!("{}/{}", kind.path, partner["id"].as_str().unwrap());
            let patch = |token: String, body: Value| {
                let (request, path) = (&request, path.clone());
                async move { call(request, "PATCH", &path, &token, Some(body), None).await }
            };

            // Refused as a whole: the name stays too.
            for limit in [json!("2000"), Value::Null] {
                let (status, _) =
                    patch(clerk.clone(), json!({"name": "Dua", "credit_limit": limit})).await;
                assert_eq!(status, 403);
            }
            // The same limit sent back is no change.
            let (status, resp) = patch(
                clerk.clone(),
                json!({"name": "Tiga", "credit_limit": "1000.00"}),
            )
            .await;
            assert_eq!(status, 200, "{resp}");
            assert_eq!(resp["data"]["name"], "Tiga");

            for bad in ["-1", "1.234", "", "ten", "100000000000000000"] {
                let (status, _) = patch(finance.clone(), json!({"credit_limit": bad})).await;
                assert_eq!(status, 422, "{bad}");
            }
            let (_, resp) = patch(finance.clone(), json!({"credit_limit": "0"})).await;
            assert_eq!(resp["data"]["credit_limit"], "0.00");
            let (_, resp) = patch(finance.clone(), json!({"credit_limit": null})).await;
            assert_eq!(resp["data"]["credit_limit"], Value::Null);
        }
    })
    .await;
}
