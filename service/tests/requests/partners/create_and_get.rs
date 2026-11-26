use loco_rs::testing::prelude::*;
use serde_json::json;
use serial_test::serial;
use zerpto_partner::app::App;

use super::{call::call, kinds::ALL, owner::Owner};
use crate::requests::support::DISTRICT;

const NPWP: &str = "01.234.567.8-423.000";

#[tokio::test]
#[serial]
async fn a_partner_is_created_and_read_back() {
    request::<App, _, _>(|request, ctx| async move {
        let owner = Owner::sign_in(&ctx);
        let token = &owner.token;
        for kind in ALL {
            let (status, resp) = call(
                &request,
                "POST",
                kind.path,
                token,
                Some(json!({
                    "code": " X-0042 ",
                    "name": "PT Sumber Makmur Abadi",
                    "email": " Finance@SumberMakmur.co.id ",
                    "phone": "+62 22 4231 8800",
                    "tax_id": NPWP,
                    "address": {
                        "region_id": format!("reg-{DISTRICT}"),
                        "line1": "Jl. Asia Afrika No. 25",
                        "village": "Braga"
                    },
                    "payment_terms_days": 45,
                })),
                None,
            )
            .await;
            assert_eq!(status, 201, "{resp}");
            assert_eq!(resp["meta"], json!({}));
            let partner = &resp["data"];
            let id = partner["id"].as_str().unwrap();
            assert!(id.starts_with(&format!("{}-", kind.prefix)), "{id}");
            assert_eq!(partner["code"], "X-0042");
            assert_eq!(partner["name"], "PT Sumber Makmur Abadi");
            assert_eq!(partner["email"], "finance@sumbermakmur.co.id");
            assert_eq!(partner["phone"], "+62 22 4231 8800");
            assert_eq!(partner["tax_id"], NPWP);
            assert_eq!(partner["payment_terms_days"], 45);
            assert_eq!(partner["status"], "active");
            // The region fields are filled in by reference-data.
            assert_eq!(partner["address"]["region_id"], format!("reg-{DISTRICT}"));
            assert_eq!(partner["address"]["country"], "ID");
            assert_eq!(partner["address"]["province"], "DKI Jakarta");
            assert_eq!(partner["address"]["line1"], "Jl. Asia Afrika No. 25");
            assert_eq!(partner["address"]["village"], "Braga");
            assert!(partner["created_at"].is_string());
            assert!(partner["updated_at"].is_string());

            let path = format!("{}/{id}", kind.path);
            let (status, got) = call(&request, "GET", &path, token, None, None).await;
            assert_eq!(status, 200);
            assert_eq!(got["data"], *partner);
            assert_eq!(got["meta"], json!({}));

            // A prefix of the other kind, a nil id and nonsense are all unknown.
            let other = id.replacen(kind.prefix, kind.other_prefix, 1);
            for bad in [
                other.as_str(),
                &format!("{}-00000000-0000-0000-0000-000000000000", kind.prefix),
                "nonsense",
            ] {
                let path = format!("{}/{bad}", kind.path);
                let (status, resp) = call(&request, "GET", &path, token, None, None).await;
                assert_eq!(status, 404, "{bad}");
                assert!(resp["error"]["message"].is_string());
                assert!(resp["error"].get("code").is_none());
            }
        }
    })
    .await;
}
