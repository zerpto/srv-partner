use validator::ValidationError;

use super::check_id::check_id;
use crate::http::ids::USER;

pub(super) fn check_salesperson_id(value: &str) -> Result<(), ValidationError> {
    check_id(
        value,
        USER,
        "invalid_salesperson_id",
        "The salesperson id is not a user id.",
    )
}
