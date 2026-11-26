use crate::{http::v1::controllers::partners::Resource, models::business_partners::PartnerKind};

/// What differs for customers: the permission keys are the ones `manifest.yaml`
/// declares (`partner.customers.read|manage`, prefixed with `zerpto.`).
pub(super) const RESOURCE: Resource = Resource {
    kind: PartnerKind::Customer,
    noun: "customer",
    scope: "partner.customers",
    read: &[
        "zerpto.partner.customers.read",
        "zerpto.partner.customers.manage",
    ],
    manage: &["zerpto.partner.customers.manage"],
    open_documents: (
        "customer_has_open_invoices",
        "This customer has unpaid or draft invoices. Collect or void them first.",
    ),
    not_archived: "customer_not_archived",
};
