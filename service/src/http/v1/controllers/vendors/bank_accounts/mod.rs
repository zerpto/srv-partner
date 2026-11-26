//! `/v1/partner/vendors/{id}/bank-accounts`. Reading needs the permission to
//! see vendors; every write needs `bank-accounts.manage`.

pub mod create;
pub mod delete;
pub mod list;
mod parse_id;
mod render;
pub mod update;
