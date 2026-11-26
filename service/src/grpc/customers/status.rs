use zerpto_proto::partner::v1::CustomerStatus;

use crate::models::business_partners::PartnerStatus;

/// The proto status of a stored customer's `status` column.
pub(super) fn proto_status(status: &str) -> CustomerStatus {
    if status == PartnerStatus::Archived.as_str() {
        CustomerStatus::Archived
    } else {
        CustomerStatus::Active
    }
}
