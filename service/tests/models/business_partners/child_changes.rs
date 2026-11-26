use loco_rs::testing::prelude::*;
use serial_test::serial;
use uuid::Uuid;
use zerpto_partner::{
    app::App,
    models::{
        business_partners::{Model, PartnerKind},
        partner_bank_accounts::{self, BankAccountChanges, BankAccountInput},
        partner_contacts::{self, ContactInput},
    },
};

use super::events_of::events_of;
use crate::support::new_partner::new_partner;

#[tokio::test]
#[serial]
async fn child_changes_record_their_own_events_and_updated_without_values() {
    let boot = boot_test::<App>().await.unwrap();
    let db = &boot.app_context.db;
    let tenant = Uuid::now_v7();
    let vendor = Model::create_in_tenant(db, tenant, PartnerKind::Vendor, new_partner("VND-1"))
        .await
        .unwrap()
        .unwrap();

    let contact = ContactInput {
        name: "Budi".to_string(),
        ..ContactInput::default()
    };
    let actor = Uuid::now_v7();
    let contact = partner_contacts::Model::add_to(db, &vendor, contact, Some(actor))
        .await
        .unwrap()
        .unwrap();
    let account = partner_bank_accounts::Model::add_to(
        db,
        &vendor,
        BankAccountInput {
            bank_name: "SECRET-BANK".to_string(),
            account_number: "SECRET-NUMBER".to_string(),
            account_holder: "SECRET-HOLDER".to_string(),
            primary: true,
        },
        Some(actor),
    )
    .await
    .unwrap()
    .unwrap();

    // The same value again: no event.
    partner_bank_accounts::Model::change_on(
        db,
        &vendor,
        account.id,
        BankAccountChanges {
            primary: Some(true),
            ..BankAccountChanges::default()
        },
        Some(actor),
    )
    .await
    .unwrap()
    .unwrap();

    partner_contacts::Model::remove_from(db, &vendor, contact.id, None)
        .await
        .unwrap()
        .unwrap();

    let events = events_of(db, tenant).await;
    let subjects: Vec<&str> = events.iter().map(|event| event.0.as_str()).collect();
    assert_eq!(
        subjects,
        [
            "zerpto.partner.vendor.created",
            "zerpto.partner.contact.changed",
            "zerpto.partner.vendor.updated",
            "zerpto.partner.bank_account.changed",
            "zerpto.partner.vendor.updated",
            "zerpto.partner.contact.changed",
            "zerpto.partner.vendor.updated",
        ],
        "{events:?}"
    );
    // The vendor's own `updated` names the field and never carries values.
    for (event, field) in [(&events[2], "contacts"), (&events[4], "bank_accounts")] {
        assert_eq!(
            event.1["data"]["changed_fields"],
            serde_json::json!([field])
        );
    }
    assert_eq!(events[1].1["data"]["change"], "added");
    assert_eq!(events[1].1["data"]["partner_kind"], "vendor");
    assert_eq!(events[1].1["data"]["contact_id"], contact.id.to_string());
    assert_eq!(events[1].1["data"]["actor_id"], actor.to_string());
    assert_eq!(events[3].1["data"]["change"], "added");
    assert_eq!(
        events[3].1["data"]["bank_account_id"],
        account.id.to_string()
    );
    assert_eq!(events[5].1["data"]["change"], "removed");
    assert!(events[5].1["data"]["actor_id"].is_null());
    // No event carries a secret.
    for event in &events {
        assert!(!event.1.to_string().contains("SECRET"), "{}", event.1);
    }

    // The vendor remembers who changed it last: the removal had no user.
    let vendor = Model::find_in_tenant(db, tenant, PartnerKind::Vendor, vendor.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(vendor.updated_by, None);
}
