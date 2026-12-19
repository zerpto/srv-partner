use loco_rs::testing::prelude::*;
use sea_orm::{sea_query::Expr, ColumnTrait, EntityTrait, QueryFilter};
use serde_json::{json, Value};
use serial_test::serial;
use uuid::Uuid;
use zerpto_partner::{app::App, models::_entities::business_partners};

use super::{add::add, call::call, kinds::ALL, owner::Owner};

const BAD: [&str; 7] = [
    "081234567890",
    "+62 21 5790 1200",
    "+62-21-57901200",
    "+0812345678",
    "+1234567",
    "+1234567890123456",
    "6281234567890",
];

fn error_field(resp: &Value) -> &Value {
    &resp["error"]["details"][0]["field"]
}

#[tokio::test]
#[serial]
async fn a_phone_is_e164_on_create_and_update() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        for kind in ALL {
            for (index, bad) in BAD.iter().enumerate() {
                let body = json!({"code": format!("P-{index}"), "name": "Toko Maju", "phone": bad});
                let (status, resp) = call(&request, "POST", kind.path, token, Some(body), None).await;
                assert_eq!(status, 422, "{bad}: {resp}");
                assert_eq!(error_field(&resp), "phone", "{resp}");
            }

            // Valid, and blank is no phone.
            let ok = add(&request, kind, token, json!({"code": "P-OK", "name": "Toko Maju", "phone": "+622157901200"})).await;
            assert_eq!(ok["phone"], "+622157901200");
            let blank = add(&request, kind, token, json!({"code": "P-BL", "name": "Toko Maju", "phone": "  "})).await;
            assert_eq!(blank["phone"], Value::Null);

            let one = format!("{}/{}", kind.path, ok["id"].as_str().unwrap());
            for bad in BAD {
                let (status, resp) = call(&request, "PATCH", &one, token, Some(json!({"phone": bad})), None).await;
                assert_eq!(status, 422, "{bad}: {resp}");
                assert_eq!(error_field(&resp), "phone");
            }
            let (status, resp) = call(&request, "PATCH", &one, token, Some(json!({"phone": "+6281234567890"})), None).await;
            assert_eq!(status, 200, "{resp}");
            assert_eq!(resp["data"]["phone"], "+6281234567890");

            // Contacts: on a new partner, and on their own calls.
            let body = json!({"code": "P-C", "name": "Toko Maju", "contacts": [{"name": "Wati", "phone": "0812"}]});
            let (status, resp) = call(&request, "POST", kind.path, token, Some(body), None).await;
            assert_eq!(status, 422, "{resp}");
            let contacts = format!("{one}/contacts");
            let (status, resp) = call(&request, "POST", &contacts, token, Some(json!({"name": "Wati", "phone": "+62 812"})), None).await;
            assert_eq!(status, 422, "{resp}");
            assert_eq!(error_field(&resp), "phone");
            let (status, resp) = call(&request, "POST", &contacts, token, Some(json!({"name": "Wati", "phone": "+6281234567890"})), None).await;
            assert_eq!(status, 201, "{resp}");
            assert_eq!(resp["data"]["phone"], "+6281234567890");
            let contact = format!("{contacts}/{}", resp["data"]["id"].as_str().unwrap());
            let (status, resp) = call(&request, "PATCH", &contact, token, Some(json!({"phone": "0812"})), None).await;
            assert_eq!(status, 422, "{resp}");
            let (status, resp) = call(&request, "PATCH", &contact, token, Some(json!({"name": "Wati W"})), None).await;
            assert_eq!(status, 200, "{resp}");
            assert_eq!(resp["data"]["phone"], "+6281234567890", "left out stays");
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn a_patch_without_phone_keeps_an_old_format() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        for kind in ALL {
            let partner = add(
                &request,
                kind,
                token,
                json!({"code": "O-1", "name": "Toko Lama"}),
            )
            .await;
            let text = partner["id"].as_str().unwrap();
            let id = Uuid::parse_str(text.split_once('-').unwrap().1).unwrap();
            // A number saved before the rule.
            business_partners::Entity::update_many()
                .col_expr(
                    business_partners::Column::Phone,
                    Expr::value("+62 21 5790 1200"),
                )
                .filter(business_partners::Column::Id.eq(id))
                .exec(&ctx.db)
                .await
                .unwrap();

            let one = format!("{}/{text}", kind.path);
            let (status, resp) = call(
                &request,
                "PATCH",
                &one,
                token,
                Some(json!({"name": "Toko Baru"})),
                None,
            )
            .await;
            assert_eq!(status, 200, "{resp}");
            assert_eq!(resp["data"]["phone"], "+62 21 5790 1200");
            let (_, resp) = call(&request, "GET", &one, token, None, None).await;
            assert_eq!(
                resp["data"]["phone"], "+62 21 5790 1200",
                "returned as saved"
            );
        }
    })
    .await;
}
