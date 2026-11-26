use std::time::SystemTime;

use zerpto_core::helpers::format_amount;
use zerpto_proto::partner::v1::Vendor;

use super::status::proto_status;
use crate::models::business_partners::Model;

/// A stored vendor as the contract describes it.
pub(super) fn describe(vendor: Model) -> Vendor {
    let address = vendor.address().map(Into::into);
    let credit_limit = vendor.credit_limit.as_ref().map(format_amount);
    Vendor {
        vendor_id: vendor.id.to_string(),
        code: vendor.code,
        name: vendor.name,
        email: vendor.email,
        phone: vendor.phone,
        tax_id: vendor.tax_id,
        address,
        payment_terms_days: u32::try_from(vendor.payment_terms_days).unwrap_or(0),
        status: proto_status(&vendor.status).into(),
        created_at: Some(SystemTime::from(vendor.created_at).into()),
        updated_at: Some(SystemTime::from(vendor.updated_at).into()),
        credit_limit,
    }
}
