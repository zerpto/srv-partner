use zerpto_partner::models::business_partners::NewPartner;

/// A partner to add with `code`, and nothing else set.
pub fn new_partner(code: &str) -> NewPartner {
    NewPartner {
        code: code.to_string(),
        name: format!("Toko {code}"),
        payment_terms_days: 30,
        ..NewPartner::default()
    }
}
