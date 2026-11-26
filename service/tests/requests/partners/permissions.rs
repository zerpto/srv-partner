use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use uuid::Uuid;
use zerpto_partner::app::App;

use super::{add::add, call::call, kinds::ALL};
use crate::requests::support::{
    token_for, token_without_tenant, AuthorizationStub, InvoicingStub, RegionsStub,
};

#[tokio::test]
#[serial]
async fn permissions_and_tenant_isolation() {
    request::<App, _, _>(|request, ctx| async move {
        let (_regions, _invoicing) = (RegionsStub::start(), InvoicingStub::start(0));
        let (owner, reader, manager, other) = (
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
            Uuid::now_v7(),
        );
        let _authorization = AuthorizationStub::start(&[
            (
                owner,
                &[
                    "zerpto.partner.customers.manage",
                    "zerpto.partner.vendors.manage",
                ][..],
            ),
            (
                reader,
                &[
                    "zerpto.partner.customers.read",
                    "zerpto.partner.vendors.read",
                ][..],
            ),
            (
                manager,
                &[
                    "zerpto.partner.customers.manage",
                    "zerpto.partner.vendors.manage",
                ][..],
            ),
            // Customers permissions open no vendor endpoint, and the other way round.
            (other, &["zerpto.partner.vendors.manage"][..]),
        ]);
        let tenant = Uuid::now_v7();
        let owner_token = token_for(&ctx, owner, tenant);
        let reader_token = token_for(&ctx, reader, tenant);

        for kind in ALL {
            let partner = add(
                &request,
                kind,
                &owner_token,
                json!({"code": "A-1", "name": "Toko Maju"}),
            )
            .await;
            let path = format!("{}/{}", kind.path, partner["id"].as_str().unwrap());

            // `.read` reads but changes nothing.
            let (status, _) = call(&request, "GET", &path, &reader_token, None, None).await;
            assert_eq!(status, 200);
            let (status, _) = call(&request, "GET", kind.path, &reader_token, None, None).await;
            assert_eq!(status, 200);
            for (method, target, body) in [
                (
                    "POST",
                    kind.path.to_string(),
                    Some(json!({"code": "X", "name": "Toko"})),
                ),
                ("PATCH", path.clone(), Some(json!({"name": "Toko"}))),
                ("DELETE", path.clone(), None),
                ("POST", format!("{path}/restore"), None),
                (
                    "POST",
                    format!("{path}/contacts"),
                    Some(json!({"name": "Budi"})),
                ),
                (
                    "POST",
                    "/v1/partner/categories".to_string(),
                    Some(json!({"type": "customer", "name": "Retail"})),
                ),
            ] {
                let (status, _) = call(&request, method, &target, &reader_token, body, None).await;
                assert_eq!(status, 403, "{method} {target}");
            }

            // `.manage` alone reads and writes, but only in its own tenant, where
            // the same code is free.
            let manager_token = token_for(&ctx, manager, Uuid::now_v7());
            let (status, list) = call(&request, "GET", kind.path, &manager_token, None, None).await;
            assert_eq!(status, 200);
            assert_eq!(list["meta"]["pagination"]["total_items"], 0);
            add(
                &request,
                kind,
                &manager_token,
                json!({"code": "A-1", "name": "Toko Maju"}),
            )
            .await;
            for (method, body) in [
                ("GET", None),
                ("PATCH", Some(json!({"name": "Toko"}))),
                ("DELETE", None),
            ] {
                let (status, _) = call(&request, method, &path, &manager_token, body, None).await;
                assert_eq!(status, 404, "{method}");
            }

            // No tenant yet.
            let new_token = token_without_tenant(&ctx, Uuid::now_v7());
            let (status, _) = call(&request, "GET", kind.path, &new_token, None, None).await;
            assert_eq!(status, 403);
        }

        // Only vendor permissions: customers are closed.
        let other_token = token_for(&ctx, other, tenant);
        let (status, _) = call(&request, "GET", ALL[0].path, &other_token, None, None).await;
        assert_eq!(status, 403);
        let (status, _) = call(&request, "GET", ALL[1].path, &other_token, None, None).await;
        assert_eq!(status, 200);
    })
    .await;
}
