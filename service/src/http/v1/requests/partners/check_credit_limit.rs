use sea_orm::prelude::Decimal;
use validator::ValidationError;
use zerpto_core::{helpers::parse_amount, validation::failure};

/// The first amount that no longer fits the `credit_limit` column.
const TOO_LARGE: u64 = 10_000_000_000_000_000;

/// A credit limit: a decimal string of zero or more with at most two decimals.
pub(super) fn check_credit_limit(value: &str) -> Result<(), ValidationError> {
    match parse_amount(value) {
        Some(amount) if amount < Decimal::from(TOO_LARGE) => Ok(()),
        _ => Err(failure(
            "invalid_amount",
            "Credit limit must be a number of zero or more, with at most two decimals.",
        )),
    }
}
