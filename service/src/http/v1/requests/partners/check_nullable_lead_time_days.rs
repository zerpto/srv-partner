use validator::ValidationError;
use zerpto_core::{http::nullable::Nullable, validation::failure};

pub(super) fn check_nullable_lead_time_days(value: &Nullable<i32>) -> Result<(), ValidationError> {
    match value {
        Nullable::Value(days) if *days < 0 => Err(failure(
            "invalid_lead_time_days",
            "Lead time is 0 days or more.",
        )),
        _ => Ok(()),
    }
}
