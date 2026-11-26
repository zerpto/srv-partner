use validator::ValidationError;

use super::check_id::check_id;
use crate::http::ids::ACCOUNT;

pub(super) fn check_account_id(value: &str) -> Result<(), ValidationError> {
    check_id(
        value,
        ACCOUNT,
        "invalid_account_id",
        "The account id is not an account id.",
    )
}
