use loco_rs::testing::prelude::*;
use serde_json::{json, Value};
use serial_test::serial;
use zerpto_partner::app::App;

use super::{add::add, call::call, kinds::ALL, owner::Owner};

fn names(list: &Value) -> Vec<&str> {
    list.as_array()
        .unwrap()
        .iter()
        .map(|contact| contact["name"].as_str().unwrap())
        .collect()
}

#[tokio::test]
#[serial]
async fn contacts_are_added_changed_and_removed() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        for kind in ALL {
            let partner = add(
                &request,
                kind,
                token,
                json!({
                    "code": "C-1",
                    "name": "Toko Maju",
                    "contacts": [
                        {"name": "Wati"},
                        {"name": "Budi", "role": "finance", "email": " Budi@Maju.co.id ", "primary": true},
                        {"name": "Andi"},
                    ],
                }),
            )
            .await;
            // The primary one first, then by name.
            assert_eq!(names(&partner["contacts"]), ["Budi", "Andi", "Wati"]);
            assert!(partner["contacts"][0]["id"].as_str().unwrap().starts_with("ctc-"));
            assert_eq!(partner["contacts"][0]["email"], "budi@maju.co.id");
            assert_eq!(partner["contacts"][1]["role"], "other");
            let one = format!("{}/{}", kind.path, partner["id"].as_str().unwrap());
            let path = format!("{one}/contacts");

            // A new primary one takes over; a retry adds nothing.
            let body = json!({"name": "Citra", "role": "sales", "phone": "+6281234567890", "primary": true});
            let (status, citra) =
                call(&request, "POST", &path, token, Some(body.clone()), Some("c-1")).await;
            assert_eq!(status, 201, "{citra}");
            let (status, again) =
                call(&request, "POST", &path, token, Some(body), Some("c-1")).await;
            assert_eq!(status, 201, "{again}");
            assert_eq!(again["data"]["id"], citra["data"]["id"]);
            let (_, list) = call(&request, "GET", &path, token, None, None).await;
            assert_eq!(names(&list["data"]), ["Citra", "Andi", "Budi", "Wati"]);
            assert_eq!(list["meta"]["pagination"]["total_items"], 4);
            let (_, page) =
                call(&request, "GET", &format!("{path}?per_page=3&page=2"), token, None, None).await;
            assert_eq!(names(&page["data"]), ["Wati"]);

            // Only the fields sent change; `null` clears.
            let citra = format!("{path}/{}", citra["data"]["id"].as_str().unwrap());
            let (status, resp) = call(
                &request,
                "PATCH",
                &citra,
                token,
                Some(json!({"name": " Citra Dewi ", "phone": null})),
                None,
            )
            .await;
            assert_eq!(status, 200, "{resp}");
            assert_eq!(resp["data"]["name"], "Citra Dewi");
            assert_eq!(resp["data"]["role"], "sales");
            assert_eq!(resp["data"]["phone"], Value::Null);
            assert_eq!(resp["data"]["primary"], true);

            for bad in [json!({"name": " "}), json!({"role": "boss"}), json!({"email": "x"})] {
                let (status, resp) = call(&request, "PATCH", &citra, token, Some(bad), None).await;
                assert_eq!(status, 422, "{resp}");
            }

            // Search by contact name; the partner's own `PATCH` leaves contacts be.
            let search = format!("{}?q=dewi", kind.path);
            let (_, found) = call(&request, "GET", &search, token, None, None).await;
            assert_eq!(found["meta"]["pagination"]["total_items"], 1);
            let (_, resp) =
                call(&request, "PATCH", &one, token, Some(json!({"contacts": []})), None).await;
            assert_eq!(resp["data"]["contacts"].as_array().unwrap().len(), 4);

            let (status, _) = call(&request, "DELETE", &citra, token, None, None).await;
            assert_eq!(status, 204);
            for target in [citra, format!("{path}/nope")] {
                let (status, _) = call(&request, "DELETE", &target, token, None, None).await;
                assert_eq!(status, 404, "{target}");
            }
        }
    })
    .await;
}

#[tokio::test]
#[serial]
async fn contact_limits_and_whose_they_are() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        let many = |count: usize| -> Vec<Value> {
            (0..count)
                .map(|n| json!({"name": format!("C{n}")}))
                .collect()
        };
        for kind in ALL {
            for bad in [
                json!([{"name": "A", "primary": true}, {"name": "B", "primary": true}]),
                json!(many(51)),
            ] {
                let body = json!({"code": "L-1", "name": "Toko Maju", "contacts": bad});
                let (status, resp) =
                    call(&request, "POST", kind.path, token, Some(body), None).await;
                assert_eq!(status, 422, "{resp}");
            }
            let full = add(
                &request,
                kind,
                token,
                json!({"code": "L-1", "name": "Toko Maju", "contacts": many(50)}),
            )
            .await;
            let other = add(
                &request,
                kind,
                token,
                json!({"code": "L-2", "name": "Toko Baru"}),
            )
            .await;
            let full_path = format!("{}/{}/contacts", kind.path, full["id"].as_str().unwrap());
            let (status, resp) = call(
                &request,
                "POST",
                &full_path,
                token,
                Some(json!({"name": "One more"})),
                None,
            )
            .await;
            assert_eq!(status, 422, "{resp}");

            // Another partner's contact is not reachable through this one.
            let theirs = format!(
                "{}/{}/contacts/{}",
                kind.path,
                other["id"].as_str().unwrap(),
                full["contacts"][0]["id"].as_str().unwrap()
            );
            let body = Some(json!({"name": "Mine"}));
            let (status, _) = call(&request, "PATCH", &theirs, token, body, None).await;
            assert_eq!(status, 404);

            // The other kind's prefix is no partner.
            let crossed = full_path.replace(
                &format!("/{}-", kind.prefix),
                &format!("/{}-", kind.other_prefix),
            );
            let (status, _) = call(&request, "GET", &crossed, token, None, None).await;
            assert_eq!(status, 404);
        }
    })
    .await;
}
