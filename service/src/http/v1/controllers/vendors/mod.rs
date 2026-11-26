//! `/v1/partner/vendors`: the handlers are thin, the work is in `partners`.

pub mod archive;
pub mod bank_accounts;
pub mod contacts;
pub mod create;
pub mod list;
pub mod lookup;
mod resource;
pub mod restore;
pub mod show;
pub mod update;
