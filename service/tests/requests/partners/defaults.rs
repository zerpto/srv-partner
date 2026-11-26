use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_partner::app::App;

use super::{add::add, kinds::ALL, owner::Owner};

#[tokio::test]
#[serial]
async fn only_code_and_name_are_required() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        for kind in ALL {
            let partner = add(&request, kind, token, json!({"code": "A-1", "name": "Toko Maju"})).await;
            assert_eq!(partner["payment_terms_days"], 30);
            assert_eq!(partner["email"], Value::Null);
            assert_eq!(partner["phone"], Value::Null);
            assert_eq!(partner["tax_id"], Value::Null);
            assert!(partner.get("address").is_none(), "no address yet");

            // 0 days is a real choice (pay at once), and a 16-digit NPWP is fine.
            let partner = add(
                &request,
                kind,
                token,
                json!({"code": "A-2", "name": "Toko Baru", "payment_terms_days": 0, "tax_id": "1234567890123456"}),
            )
            .await;
            assert_eq!(partner["payment_terms_days"], 0);
            assert_eq!(partner["tax_id"], "1234567890123456");

            // Blank contact details are read as none.
            let partner = add(
                &request,
                kind,
                token,
                json!({"code": "A-3", "name": "Toko Lagi", "email": " ", "phone": "", "tax_id": " "}),
            )
            .await;
            assert_eq!(partner["email"], Value::Null);
            assert_eq!(partner["phone"], Value::Null);
            assert_eq!(partner["tax_id"], Value::Null);
        }
    })
    .await;
}
