//! The reference-data service's region check (`zerpto.referencedata.v1`).

mod channel;
mod resolve;
mod unavailable;

pub use resolve::resolve;
