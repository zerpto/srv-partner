use validator::{ValidateEmail, ValidationError};
use zerpto_core::validation::failure;

/// An email address, when one is given. A blank one is read as none.
pub(super) fn check_email(value: &str) -> Result<(), ValidationError> {
    let value = value.trim();
    if value.is_empty() || value.validate_email() {
        Ok(())
    } else {
        Err(failure("invalid_email", "Email address is not valid."))
    }
}
