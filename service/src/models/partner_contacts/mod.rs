//! The people to reach at a customer or vendor: child rows of a business partner, listed with the
//! primary one first and then by name.
//!
//! At most one per partner is primary. Every change locks the partner's row, so changes to one
//! partner take turns, and records the partner's `updated` event.

mod add;
mod change;
mod changes;
mod clear_primary;
mod find;
mod input;
mod insert;
mod list_for;
mod list_page;
mod model;
mod remove;
mod role;

pub use changes::ContactChanges;
pub use input::ContactInput;
pub use role::ContactRole;

/// The most contacts one partner has.
pub const MAX_CONTACTS: usize = 50;

pub use super::_entities::partner_contacts::{ActiveModel, Column, Entity, Model};
