//! The bodies and query of the customer, vendor, contact and bank account endpoints.
//!
//! Customers and vendors have the same fields and rules (`CustomerInput`/`VendorInput` and
//! `CustomerUpdate`/`VendorUpdate` in the API contract).

mod bank_account_request;
mod check_account_id;
mod check_category_id;
mod check_contact_role;
mod check_credit_limit;
mod check_email;
mod check_id;
mod check_nullable_account_id;
mod check_nullable_category_id;
mod check_nullable_credit_limit;
mod check_nullable_email;
mod check_nullable_lead_time_days;
mod check_nullable_phone;
mod check_nullable_salesperson_id;
mod check_nullable_tax_id;
mod check_nullable_tax_rate_id;
mod check_phone;
mod check_required_text;
mod check_salesperson_id;
mod check_tax_id;
mod check_tax_rate_id;
mod clean_nullable;
mod contact_request;
mod create_partner_request;
mod list_partners_query;
mod lookup_query;
mod parse_nullable_id;
mod parse_optional_id;
mod update_bank_account_request;
mod update_contact_request;
mod update_partner_request;

pub use bank_account_request::BankAccountRequest;
pub use contact_request::ContactRequest;
pub use create_partner_request::CreatePartnerRequest;
pub use list_partners_query::ListPartnersQuery;
pub use lookup_query::{Lookup, LookupQuery};
pub use update_bank_account_request::UpdateBankAccountRequest;
pub use update_contact_request::UpdateContactRequest;
pub use update_partner_request::UpdatePartnerRequest;
