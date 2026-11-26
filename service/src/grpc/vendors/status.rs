use zerpto_proto::partner::v1::VendorStatus;

use crate::models::business_partners::PartnerStatus;

/// The proto status of a stored vendor's `status` column.
pub(super) fn proto_status(status: &str) -> VendorStatus {
    if status == PartnerStatus::Archived.as_str() {
        VendorStatus::Archived
    } else {
        VendorStatus::Active
    }
}
