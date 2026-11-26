use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_partner::app::App;

use super::{add::add, call::call, kinds::ALL, owner::Owner};
use crate::requests::support::PROVINCE;

fn with(extra: Value) -> Value {
    let mut body = json!({"code": "V-2", "name": "Toko Baru"});
    for (key, value) in extra.as_object().unwrap() {
        body[key] = value.clone();
    }
    body
}

#[tokio::test]
#[serial]
async fn create_refuses_bad_input_and_keeps_nothing() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        for kind in ALL {
            add(&request, kind, token, json!({"code": "V-1", "name": "Toko Maju"})).await;
            let cases = [
                (json!({"code": "V-1", "name": "Toko Lain"}), 409),
                (with(json!({"code": " "})), 422),
                (with(json!({"code": "x".repeat(33)})), 422),
                (with(json!({"name": "x"})), 422),
                (with(json!({"email": "not-an-email"})), 422),
                (with(json!({"tax_id": "12345"})), 422),
                (with(json!({"tax_id": "NPWP-0123456789012"})), 422),
                (with(json!({"tax_id": "1234567890123456789"})), 422),
                (with(json!({"payment_terms_days": -1})), 422),
                // reference-data's answers on the address
                (with(json!({"address": {"region_id": "reg-00000000-0000-0000-0000-000000000000"}})), 422),
                (with(json!({"address": {"region_id": "not-a-region"}})), 422),
                (with(json!({"address": {"country": "ID", "line1": "Jl. A"}})), 422),
                (with(json!({"address": {"region_id": format!("reg-{PROVINCE}")}})), 422),
                (with(json!({"address": {"line1": "Jl. A"}})), 422),
            ];
            for (body, expected) in cases {
                let (status, resp) = call(&request, "POST", kind.path, token, Some(body.clone()), None).await;
                assert_eq!(status, expected, "{body}: {resp}");
                assert!(resp["error"]["message"].is_string());
                assert!(resp["error"]["request_id"].is_string());
            }
            // A failed validation names the field at fault.
            let (_, resp) = call(&request, "POST", kind.path, token, Some(with(json!({"tax_id": "12345"}))), None).await;
            assert_eq!(resp["error"]["details"][0]["field"], "tax_id");

            let (_, list) = call(&request, "GET", kind.path, token, None, None).await;
            assert_eq!(list["meta"]["pagination"]["total_items"], 1, "nothing was kept");

            // An address typed by hand is fine for a country without region data.
            let partner = add(
                &request,
                kind,
                token,
                with(json!({"address": {"country": "sg", "line1": "18 Orchard Road"}})),
            )
            .await;
            assert_eq!(partner["address"]["country"], "SG");
            assert_eq!(partner["address"]["region_id"], Value::Null);
        }
    })
    .await;
}
