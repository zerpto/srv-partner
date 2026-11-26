use serde_json::{json, Map, Value};

use crate::models::business_partners::{Model, PartnerKind};

/// `EventEnvelope.data` of a partner event.
///
/// Shaped as the schemas in `contract.event/events/partner/` say: plain UUIDs, `tax_id` always
/// present (null when none), and `changed_fields` on `updated` only.
///
/// The id is `customer_id` or `vendor_id` by kind. Fields are additive-only.
#[must_use]
pub fn partner_data(partner: &Model, changed_fields: Option<&[&str]>) -> Value {
    let id_field = match PartnerKind::parse(&partner.kind) {
        Some(PartnerKind::Vendor) => "vendor_id",
        _ => "customer_id",
    };
    let mut data = Map::new();
    data.insert(
        "tenant_id".into(),
        json!(partner.tenant_id.hyphenated().to_string()),
    );
    data.insert(id_field.into(), json!(partner.id.hyphenated().to_string()));
    data.insert("code".into(), json!(partner.code));
    data.insert("name".into(), json!(partner.name));
    data.insert("status".into(), json!(partner.status));
    data.insert(
        "payment_terms_days".into(),
        json!(partner.payment_terms_days),
    );
    data.insert("tax_id".into(), json!(partner.tax_id));
    if let Some(changed) = changed_fields {
        data.insert("changed_fields".into(), json!(changed));
    }
    Value::Object(data)
}
