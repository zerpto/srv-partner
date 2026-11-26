//! The categories a tenant sorts its customers or its vendors into. A category
//! is for one kind (`PartnerKind`), and its name is unique per tenant and kind,
//! ignoring case.

mod create;
mod delete;
mod error;
mod find;
mod find_many;
mod list;
mod model;
mod name_taken;
mod rename;

pub use error::CategoryError;

pub use super::_entities::partner_categories::{ActiveModel, Column, Entity, Model};
