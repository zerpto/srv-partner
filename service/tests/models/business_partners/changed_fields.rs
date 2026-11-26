use chrono::Utc;
use uuid::Uuid;
use zerpto_partner::models::business_partners::Model;

fn partner() -> Model {
    let now = Utc::now().fixed_offset();
    Model {
        created_at: now,
        updated_at: now,
        id: Uuid::now_v7(),
        tenant_id: Uuid::now_v7(),
        kind: "customer".to_string(),
        code: "C-1".to_string(),
        name: "Toko Maju".to_string(),
        email: None,
        phone: None,
        tax_id: None,
        payment_terms_days: 30,
        status: "active".to_string(),
        region_id: None,
        line1: None,
        line2: None,
        country: None,
        province: None,
        district: None,
        sub_district: None,
        village: None,
        postal_code: None,
        category_id: None,
        website: None,
        vat_registered: false,
        notes: None,
        credit_limit: None,
        salesperson_id: None,
        nib: None,
        delivery_terms: None,
        lead_time_days: None,
        withholding_tax_rate_id: None,
        default_expense_account_id: None,
        default_payable_account_id: None,
        created_by: None,
        updated_by: None,
    }
}

#[test]
fn changed_fields_names_what_differs() {
    let before = partner();
    assert!(Model::changed_fields(&before, &before.clone()).is_empty());

    let mut after = before.clone();
    after.name = "PT Toko Maju".to_string();
    after.tax_id = Some("012345678901234".to_string());
    after.payment_terms_days = 14;
    after.line1 = Some("Jl. Baru 1".to_string());
    after.vat_registered = true;
    after.lead_time_days = Some(7);
    assert_eq!(
        Model::changed_fields(&before, &after),
        [
            "name",
            "tax_id",
            "payment_terms_days",
            "address",
            "vat_registered",
            "lead_time_days"
        ]
    );

    // Status is not a field of an `updated` event.
    let mut archived = before.clone();
    archived.status = "archived".to_string();
    assert!(Model::changed_fields(&before, &archived).is_empty());
}
