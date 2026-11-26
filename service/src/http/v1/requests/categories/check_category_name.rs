use validator::ValidationError;
use zerpto_core::validation::failure;

/// A category name has at most this many characters, ignoring surrounding
/// spaces.
const MAX_LENGTH: usize = 100;

pub(super) fn check_category_name(value: &str) -> Result<(), ValidationError> {
    if (1..=MAX_LENGTH).contains(&value.trim().chars().count()) {
        Ok(())
    } else {
        Err(failure(
            "invalid_name",
            "Name must be 1 to 100 characters long.",
        ))
    }
}
