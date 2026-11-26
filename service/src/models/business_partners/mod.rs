//! Customers and vendors: the same record, told apart by `kind` (the monolith's
//! `business_partners`). A code is unique per tenant and kind.

mod address_columns;
mod apply;
mod archive;
mod changed_fields;
mod changes;
mod check_category;
mod check_lists;
mod code_taken;
mod count_by_status;
mod create;
mod details;
mod error;
mod filter;
mod find;
mod find_by_code;
mod find_by_tax_id;
mod find_many;
mod kind;
mod list;
mod lock;
mod model;
mod new_partner;
mod partner_counts;
mod record_change;
mod restore;
mod sort;
mod sort_field;
mod status;
mod with_details;

pub use changes::PartnerChanges;
pub use details::PartnerDetails;
pub use error::PartnerError;
pub use filter::Filter;
pub use kind::PartnerKind;
pub use new_partner::NewPartner;
pub use partner_counts::PartnerCounts;
pub use sort::Sort;
pub use sort_field::SortField;
pub use status::PartnerStatus;

/// Payment terms of a partner that names none.
pub const DEFAULT_PAYMENT_TERMS_DAYS: i32 = 30;

pub use super::_entities::business_partners::{ActiveModel, Column, Entity, Model};
