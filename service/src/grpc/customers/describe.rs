use std::time::SystemTime;

use zerpto_core::helpers::format_amount;
use zerpto_proto::partner::v1::Customer;

use super::status::proto_status;
use crate::models::business_partners::Model;

/// A stored customer as the contract describes it.
pub(super) fn describe(customer: Model) -> Customer {
    let address = customer.address().map(Into::into);
    let credit_limit = customer.credit_limit.as_ref().map(format_amount);
    Customer {
        customer_id: customer.id.to_string(),
        code: customer.code,
        name: customer.name,
        email: customer.email,
        phone: customer.phone,
        tax_id: customer.tax_id,
        address,
        payment_terms_days: u32::try_from(customer.payment_terms_days).unwrap_or(0),
        status: proto_status(&customer.status).into(),
        created_at: Some(SystemTime::from(customer.created_at).into()),
        updated_at: Some(SystemTime::from(customer.updated_at).into()),
        credit_limit,
    }
}
