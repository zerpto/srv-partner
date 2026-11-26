//! The API id prefixes this service reads and writes.
//!
//! `zerpto-core` registers none: a prefix belongs to the owning service, and the list of all
//! prefixes (checked for collisions across services) is kept in the `contract.openapi` project.
//!
//! Encode and parse with `zerpto_core::http::ids::ApiIds::new(PREFIX)`.

/// A tenant, owned by IAM. Partner only reads it from the token.
pub const TENANT: &str = "ten";
/// A user, owned by IAM: a customer's salesperson, and who made a change.
pub const USER: &str = "usr";
/// A region, owned by reference-data.
pub const REGION: &str = "reg";
/// A tax rate, owned by tax.
pub const TAX_RATE: &str = "tax";
/// An account, owned by accounting.
pub const ACCOUNT: &str = "acc";
/// A customer.
pub const CUSTOMER: &str = "cus";
/// A vendor.
pub const VENDOR: &str = "vnd";
/// A partner category.
pub const CATEGORY: &str = "pct";
/// A contact of a customer or vendor.
pub const CONTACT: &str = "ctc";
/// A bank account of a vendor.
pub const BANK_ACCOUNT: &str = "vba";
