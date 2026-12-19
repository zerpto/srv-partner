use validator::ValidationError;
use zerpto_core::validation::failure;

use crate::models::phone_number::is_e164;

/// A phone number, when one is given: E.164, `+`, the country calling code and the digits, 8 to
/// 15 digits in all. A blank one is read as none. A bad value is refused, never fixed.
pub(super) fn check_phone(value: &str) -> Result<(), ValidationError> {
    let value = value.trim();
    if value.is_empty() || is_e164(value) {
        Ok(())
    } else {
        Err(failure(
            "invalid_phone",
            "A phone number is `+`, the country code and the digits, with no spaces (8 to 15 digits).",
        ))
    }
}
