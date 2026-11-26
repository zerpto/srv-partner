//! What the customer and vendor handlers share. Ported from the monolith's
//! `controllers/v1/partners.rs`.

mod address_problem;
mod archive;
mod bank_accounts_manage;
pub mod contacts;
mod create;
mod find;
mod list;
mod lookup;
mod partner_problem;
mod render;
mod require_credit_limit;
mod resolve_address;
mod resource;
mod restore;
mod show;
mod update;

pub use archive::archive;
pub use bank_accounts_manage::BANK_ACCOUNTS_MANAGE;
pub use create::create;
pub use find::find;
pub use list::list;
pub use lookup::lookup;
pub use partner_problem::partner_problem;
pub use resource::Resource;
pub use restore::restore;
pub use show::show;
pub use update::update;
