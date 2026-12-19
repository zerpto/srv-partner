//! The marker that a tenant's default data was seeded, so it is never seeded twice, even after the
//! tenant deleted what was seeded.

mod exists;
mod model;

pub use super::_entities::partner_seeds::{ActiveModel, Column, Entity, Model};

/// The `name` of the marker of the default partner categories.
pub const CATEGORIES: &str = "categories";
