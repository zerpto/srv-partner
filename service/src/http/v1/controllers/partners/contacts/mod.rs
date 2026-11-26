//! What the contact handlers of customers and vendors share.

mod create;
mod delete;
mod list;
mod parse_id;
mod render;
mod update;

pub use create::create;
pub use delete::delete;
pub use list::list;
pub use update::update;
