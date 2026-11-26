use crate::{http::v1::controllers::partners::Resource, models::business_partners::PartnerKind};

/// What differs for vendors: the permission keys are the ones `manifest.yaml`
/// declares (`partner.vendors.read|manage`, prefixed with `zerpto.`).
pub(super) const RESOURCE: Resource = Resource {
    kind: PartnerKind::Vendor,
    noun: "vendor",
    scope: "partner.vendors",
    read: &[
        "zerpto.partner.vendors.read",
        "zerpto.partner.vendors.manage",
    ],
    manage: &["zerpto.partner.vendors.manage"],
    open_documents: (
        "vendor_has_open_bills",
        "This vendor has unpaid or draft bills. Settle or void them first.",
    ),
    not_archived: "vendor_not_archived",
};
