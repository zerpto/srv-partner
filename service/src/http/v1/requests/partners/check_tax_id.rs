use validator::ValidationError;
use zerpto_core::validation::rules;

/// An NPWP, when one is given: 15 or 16 digits (the monolith's rule, now
/// `zerpto_core::validation::rules::tax_id`). A blank one is read as none.
pub(super) fn check_tax_id(value: &str) -> Result<(), ValidationError> {
    if value.trim().is_empty() {
        return Ok(());
    }
    rules::tax_id(value)
}
