use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_partner::app::App;

use super::{
    add::add,
    call::call,
    kinds::{CUSTOMERS, VENDORS},
    owner::Owner,
};
use crate::requests::support::{token_for, AuthorizationStub, InvoicingStub, RegionsStub};

fn account(bank: &str, number: &str, primary: bool) -> Value {
    json!({
        "bank_name": bank,
        "account_number": number,
        "account_holder": "PT Sumber",
        "primary": primary,
    })
}

#[tokio::test]
#[serial]
async fn bank_accounts_are_added_changed_and_removed() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let vendor = add(
            &request,
            VENDORS,
            token,
            json!({
                "code": "B-1",
                "name": "Sumber",
                "bank_accounts": [account("Mandiri", "1", false), account("BCA", "2", false)],
            }),
        )
        .await;
        assert_eq!(vendor["bank_accounts"][0]["bank_name"], "BCA");
        assert!(vendor["bank_accounts"][0]["id"]
            .as_str()
            .unwrap()
            .starts_with("vba-"));
        let one = format!("{}/{}", VENDORS.path, vendor["id"].as_str().unwrap());
        let path = format!("{one}/bank-accounts");

        let body = account("Permata", "3", true);
        let (status, added) = call(
            &request,
            "POST",
            &path,
            token,
            Some(body.clone()),
            Some("b-1"),
        )
        .await;
        assert_eq!(status, 201, "{added}");
        let (_, again) = call(&request, "POST", &path, token, Some(body), Some("b-1")).await;
        assert_eq!(again["data"]["id"], added["data"]["id"]);
        let (_, list) = call(&request, "GET", &path, token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 3);
        assert_eq!(list["data"][0]["id"], added["data"]["id"]);

        // Another becomes primary; only the fields sent change.
        let bca = format!(
            "{path}/{}",
            vendor["bank_accounts"][0]["id"].as_str().unwrap()
        );
        let (status, resp) = call(
            &request,
            "PATCH",
            &bca,
            token,
            Some(json!({"account_number": " 9 ", "primary": true})),
            None,
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["account_number"], "9");
        assert_eq!(resp["data"]["bank_name"], "BCA");
        let (_, list) = call(&request, "GET", &path, token, None, None).await;
        assert_eq!(list["data"][0]["bank_name"], "BCA");
        assert_eq!(list["data"][1]["primary"], false);

        let blank = Some(json!({"account_holder": " "}));
        let (status, _) = call(&request, "PATCH", &bca, token, blank, None).await;
        assert_eq!(status, 422);

        // The vendor's own `PATCH` leaves the accounts be.
        let body = Some(json!({"bank_accounts": []}));
        let (_, resp) = call(&request, "PATCH", &one, token, body, None).await;
        assert_eq!(resp["data"]["bank_accounts"].as_array().unwrap().len(), 3);

        let (status, _) = call(&request, "DELETE", &bca, token, None, None).await;
        assert_eq!(status, 204);
        let (status, _) = call(&request, "DELETE", &bca, token, None, None).await;
        assert_eq!(status, 404);

        // Two are left: 18 more fit.
        for n in 0..19 {
            let body = Some(account("BNI", &n.to_string(), false));
            let (status, resp) = call(&request, "POST", &path, token, body, None).await;
            assert_eq!(status, if n < 18 { 201 } else { 422 }, "{resp}");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn bank_account_writes_need_their_own_permission() {
    request::<App, _, _>(|request, ctx| async move {
        let (_regions, _invoicing) = (RegionsStub::start(), InvoicingStub::start(0));
        let (user, tenant) = (Uuid::now_v7(), Uuid::now_v7());
        let _authorization = AuthorizationStub::start(&[(
            user,
            &[
                "zerpto.partner.vendors.manage",
                "zerpto.partner.customers.manage",
            ][..],
        )]);
        let token = token_for(&ctx, user, tenant);

        let body = json!({
            "code": "B-1",
            "name": "Sumber",
            "bank_accounts": [account("BCA", "1", false)],
        });
        let (status, resp) = call(&request, "POST", VENDORS.path, &token, Some(body), None).await;
        assert_eq!(status, 403, "{resp}");
        let (_, list) = call(&request, "GET", VENDORS.path, &token, None, None).await;
        assert_eq!(list["meta"]["pagination"]["total_items"], 0);

        // An empty list sets nothing.
        let vendor = add(
            &request,
            VENDORS,
            &token,
            json!({"code": "B-1", "name": "Sumber", "bank_accounts": []}),
        )
        .await;
        let path = format!(
            "{}/{}/bank-accounts",
            VENDORS.path,
            vendor["id"].as_str().unwrap()
        );
        let (status, _) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(status, 200);
        let one = format!("{path}/vba-{}", Uuid::now_v7());
        for (method, target, body) in [
            ("POST", &path, Some(account("BCA", "1", false))),
            ("PATCH", &one, Some(json!({"primary": true}))),
            ("DELETE", &one, None),
        ] {
            let (status, _) = call(&request, method, target, &token, body, None).await;
            assert_eq!(status, 403, "{method}");
        }

        // Customers have no bank accounts.
        let customer = add(
            &request,
            CUSTOMERS,
            &token,
            json!({"code": "B-1", "name": "Toko Maju", "bank_accounts": [account("BCA", "1", false)]}),
        )
        .await;
        let path = format!(
            "{}/{}/bank-accounts",
            CUSTOMERS.path,
            customer["id"].as_str().unwrap()
        );
        let (status, _) = call(&request, "GET", &path, &token, None, None).await;
        assert_eq!(status, 404);
    })
    .await;
}
