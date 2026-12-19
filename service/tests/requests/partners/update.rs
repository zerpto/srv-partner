use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_partner::app::App;

use super::{add::add, call::call, kinds::ALL, owner::Owner};
use crate::requests::support::{DISTRICT, PROVINCE};

const NPWP: &str = "01.234.567.8-423.000";

#[tokio::test]
#[serial]
async fn update_changes_only_the_fields_sent() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        for kind in ALL {
            add(&request, kind, token, json!({"code": "V-9", "name": "Toko Lain"})).await;
            let partner = add(
                &request,
                kind,
                token,
                json!({"code": "V-1", "name": "Toko Maju", "email": "a@b.co", "phone": "+6281234567890", "tax_id": NPWP, "payment_terms_days": 30}),
            )
            .await;
            let path = format!("{}/{}", kind.path, partner["id"].as_str().unwrap());
            let patch = |body: Value| {
                let (request, path) = (&request, path.clone());
                async move { call(request, "PATCH", &path, token, Some(body), None).await }
            };

            let (status, resp) = patch(json!({"name": "PT Toko Maju", "payment_terms_days": 45, "status": "archived"})).await;
            assert_eq!(status, 200, "{resp}");
            assert_eq!(resp["data"]["name"], "PT Toko Maju");
            assert_eq!(resp["data"]["payment_terms_days"], 45);
            assert_eq!(resp["data"]["status"], "active", "status only changes by archiving");
            // Fields left out stay.
            assert_eq!(resp["data"]["code"], "V-1");
            assert_eq!(resp["data"]["email"], "a@b.co");
            assert_eq!(resp["data"]["tax_id"], NPWP);
            assert_eq!(resp["meta"], json!({}));

            // `null` clears email, phone and tax id; the rest stays.
            let (_, resp) = patch(json!({"email": null, "phone": null, "tax_id": null})).await;
            assert_eq!(resp["data"]["email"], Value::Null);
            assert_eq!(resp["data"]["phone"], Value::Null);
            assert_eq!(resp["data"]["tax_id"], Value::Null);
            assert_eq!(resp["data"]["name"], "PT Toko Maju");
            let (_, resp) = patch(json!({"payment_terms_days": 0})).await;
            assert_eq!(resp["data"]["payment_terms_days"], 0);

            // The code can change; the address is replaced as a whole.
            let (_, resp) = patch(json!({"code": "V-2", "address": {"region_id": format!("reg-{DISTRICT}"), "line1": "Jl. Baru 1"}})).await;
            assert_eq!(resp["data"]["code"], "V-2");
            assert_eq!(resp["data"]["address"]["line1"], "Jl. Baru 1");
            assert_eq!(resp["data"]["address"]["province"], "DKI Jakarta");
            let (_, resp) = patch(json!({"name": "Toko Maju Jaya"})).await;
            assert_eq!(resp["data"]["address"]["line1"], "Jl. Baru 1", "left out stays");
            let (_, resp) = patch(json!({"address": {"country": "SG", "line1": "18 Orchard Road"}})).await;
            assert_eq!(resp["data"]["address"]["line1"], "18 Orchard Road");
            assert_eq!(resp["data"]["address"]["province"], Value::Null, "replaced, not merged");

            for (body, expected) in [
                (json!({"code": "V-9"}), 409),
                (json!({"code": " "}), 422),
                (json!({"name": "x"}), 422),
                (json!({"email": "nope"}), 422),
                (json!({"tax_id": "123"}), 422),
                (json!({"payment_terms_days": -5}), 422),
                (json!({"address": {"region_id": format!("reg-{PROVINCE}")}}), 422),
            ] {
                let (status, resp) = patch(body.clone()).await;
                assert_eq!(status, expected, "{body}: {resp}");
            }
            // Keeping its own code is not a clash.
            let (status, _) = patch(json!({"code": "V-2"})).await;
            assert_eq!(status, 200);

            let missing = format!("{}/{}-00000000-0000-0000-0000-000000000000", kind.path, kind.prefix);
            let (status, _) = call(&request, "PATCH", &missing, token, Some(json!({"name": "Toko"})), None).await;
            assert_eq!(status, 404);
        }
    })
    .await;
}
