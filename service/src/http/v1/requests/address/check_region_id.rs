use validator::ValidationError;
use zerpto_core::{http::ids::ApiIds, validation::failure};

use crate::http::ids::REGION;

/// A `region_id` is a `reg-` id; whether the region exists is reference-data's
/// to say (`unknown_region`).
pub(super) fn check_region_id(value: &str) -> Result<(), ValidationError> {
    if ApiIds::new(REGION).parse(value).is_none() {
        return Err(failure("unknown_region", "This region does not exist."));
    }
    Ok(())
}
