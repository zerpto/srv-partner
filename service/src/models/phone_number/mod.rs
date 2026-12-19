//! Phone numbers as E.164: `+`, the country calling code and the digits, no spaces, 8 to 15 digits
//! in all (`+6281234567890`).
//!
//! The rule is here once: the request types check with `is_e164`. A bad value is refused, never
//! fixed. Numbers saved before the rule stay as saved until their record is edited.

mod is_e164;

pub use is_e164::is_e164;
