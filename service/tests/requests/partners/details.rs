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

#[tokio::test]
#[serial]
async fn each_kind_keeps_its_own_new_fields() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let (user, tax, expense, payable) = (
            format!("usr-{}", Uuid::now_v7()),
            format!("tax-{}", Uuid::now_v7()),
            format!("acc-{}", Uuid::now_v7()),
            format!("acc-{}", Uuid::now_v7()),
        );
        let body = json!({
            "code": "N-1",
            "name": "Toko Maju",
            "website": " majubersama.co.id ",
            "vat_registered": true,
            "notes": "Back gate.\nBefore 15:00.",
            "salesperson_id": user,
            "nib": "9120001234567",
            "delivery_terms": "DAP Cikarang",
            "lead_time_days": 7,
            "withholding_tax_rate_id": tax,
            "default_expense_account_id": expense,
            "default_payable_account_id": payable,
        });

        let customer = add(&request, CUSTOMERS, token, body.clone()).await;
        assert_eq!(customer["website"], "majubersama.co.id");
        assert_eq!(customer["vat_registered"], true);
        assert_eq!(customer["notes"], "Back gate.\nBefore 15:00.");
        assert_eq!(customer["salesperson_id"], user);
        assert_eq!(customer["contacts"], json!([]));
        assert_eq!(customer["logo_url"], Value::Null);
        assert!(customer.get("nib").is_none());
        assert!(customer.get("bank_accounts").is_none());

        let vendor = add(&request, VENDORS, token, body).await;
        assert_eq!(vendor["nib"], "9120001234567");
        assert_eq!(vendor["delivery_terms"], "DAP Cikarang");
        assert_eq!(vendor["lead_time_days"], 7);
        assert_eq!(vendor["withholding_tax_rate_id"], tax);
        assert_eq!(vendor["default_expense_account_id"], expense);
        assert_eq!(vendor["default_payable_account_id"], payable);
        assert_eq!(vendor["bank_accounts"], json!([]));
        assert!(vendor.get("salesperson_id").is_none());

        let path = format!("{}/{}", VENDORS.path, vendor["id"].as_str().unwrap());
        let (status, resp) = call(
            &request,
            "PATCH",
            &path,
            token,
            Some(json!({"nib": null, "lead_time_days": null, "withholding_tax_rate_id": null})),
            None,
        )
        .await;
        assert_eq!(status, 200, "{resp}");
        assert_eq!(resp["data"]["nib"], Value::Null);
        assert_eq!(resp["data"]["lead_time_days"], Value::Null);
        assert_eq!(resp["data"]["withholding_tax_rate_id"], Value::Null);
        assert_eq!(resp["data"]["delivery_terms"], "DAP Cikarang");

        let list = format!("{}?salesperson_id={user}", CUSTOMERS.path);
        let (_, found) = call(&request, "GET", &list, token, None, None).await;
        assert_eq!(found["meta"]["pagination"]["total_items"], 1);
        let list = format!("{}?salesperson_id=usr-{}", CUSTOMERS.path, Uuid::now_v7());
        let (_, found) = call(&request, "GET", &list, token, None, None).await;
        assert_eq!(found["meta"]["pagination"]["total_items"], 0);
        let list = format!("{}?salesperson_id=nope", CUSTOMERS.path);
        let (status, _) = call(&request, "GET", &list, token, None, None).await;
        assert_eq!(status, 400);

        for (kind, bad) in [
            (CUSTOMERS, json!({"salesperson_id": "tax-1"})),
            (VENDORS, json!({"lead_time_days": -1})),
            (VENDORS, json!({"default_expense_account_id": "usr-1"})),
        ] {
            let mut body = json!({"code": "N-2", "name": "Toko Baru"});
            for (key, value) in bad.as_object().unwrap() {
                body[key] = value.clone();
            }
            let (status, resp) = call(&request, "POST", kind.path, token, Some(body), None).await;
            assert_eq!(status, 422, "{resp}");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn search_covers_email_tax_id_and_city() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        for kind in [CUSTOMERS, VENDORS] {
            add(
                &request,
                kind,
                token,
                json!({
                    "code": "S-1",
                    "name": "Toko Maju",
                    "email": "ap@sumber.co.id",
                    "tax_id": "01.234.567.8-423.000",
                    "address": {"country": "SG", "district": "Orchard", "line1": "18 Orchard Road"},
                }),
            )
            .await;
            for (q, total) in [
                ("SUMBER", 1),
                ("423.000", 1),
                ("orchard", 1),
                ("bandung", 0),
            ] {
                let path = format!("{}?q={q}", kind.path);
                let (_, list) = call(&request, "GET", &path, token, None, None).await;
                assert_eq!(list["meta"]["pagination"]["total_items"], total, "{q}");
            }
        }
    })
    .await;
}
