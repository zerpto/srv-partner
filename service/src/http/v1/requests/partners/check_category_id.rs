use validator::ValidationError;

use super::check_id::check_id;
use crate::http::ids::CATEGORY;

pub(super) fn check_category_id(value: &str) -> Result<(), ValidationError> {
    check_id(
        value,
        CATEGORY,
        "unknown_category",
        "This category does not exist.",
    )
}
