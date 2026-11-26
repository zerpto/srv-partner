//! `/v1` route handlers: parse, call a model method, render.
//!
//! `customers` and `vendors` hold the handlers of each resource.
//!
//! Both are business partners with the same fields and rules, so the work is done once in
//! `partners` and each resource only says what differs (`Resource`).

pub mod caller;
pub mod categories;
pub mod customers;
pub mod partners;
pub mod vendors;
