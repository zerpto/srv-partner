use crate::models::business_partners::PartnerKind;

/// The categories a tenant gets when partner is enabled for it: the kind and the name. The names
/// are fixed English text, never translated, and already trimmed (as the API stores them).
pub const DEFAULT_CATEGORIES: [(PartnerKind, &str); 13] = [
    (PartnerKind::Customer, "Retail"),
    (PartnerKind::Customer, "Wholesale/Distributor"),
    (PartnerKind::Customer, "Corporate"),
    (PartnerKind::Customer, "Government"),
    (PartnerKind::Customer, "Individual"),
    (PartnerKind::Vendor, "Goods for resale"),
    (PartnerKind::Vendor, "Raw materials"),
    (PartnerKind::Vendor, "Packaging"),
    (PartnerKind::Vendor, "Logistics"),
    (PartnerKind::Vendor, "Office & supplies"),
    (PartnerKind::Vendor, "Utilities"),
    (PartnerKind::Vendor, "Professional services"),
    (PartnerKind::Vendor, "Equipment & maintenance"),
];
