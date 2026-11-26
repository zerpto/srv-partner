use validator::ValidationError;
use zerpto_core::validation::failure;

/// A text that is not blank.
pub(super) fn check_required_text(value: &str) -> Result<(), ValidationError> {
    if value.trim().is_empty() {
        Err(failure("required", "This field is required."))
    } else {
        Ok(())
    }
}
