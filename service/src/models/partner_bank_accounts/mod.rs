//! The bank accounts a vendor is paid into: child rows of a business partner, listed with the
//! primary one first and then by bank name.
//!
//! At most one per vendor is primary. Every change locks the vendor's row and records its `updated`
//! event, which never carries account details. Customers have none.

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

pub use changes::BankAccountChanges;
pub use input::BankAccountInput;

/// The most bank accounts one vendor has.
pub const MAX_BANK_ACCOUNTS: usize = 20;

pub use super::_entities::partner_bank_accounts::{ActiveModel, Column, Entity, Model};
