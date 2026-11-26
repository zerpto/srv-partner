use validator::ValidationError;

use super::check_id::check_id;
use crate::http::ids::TAX_RATE;

pub(super) fn check_tax_rate_id(value: &str) -> Result<(), ValidationError> {
    check_id(
        value,
        TAX_RATE,
        "invalid_tax_rate_id",
        "The withholding tax rate id is not a tax rate id.",
    )
}
