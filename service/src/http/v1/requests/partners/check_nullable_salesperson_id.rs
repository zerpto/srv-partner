use validator::ValidationError;
use zerpto_core::http::nullable::Nullable;

use super::check_salesperson_id::check_salesperson_id;

pub(super) fn check_nullable_salesperson_id(
    value: &Nullable<String>,
) -> Result<(), ValidationError> {
    match value {
        Nullable::Value(text) => check_salesperson_id(text),
        Nullable::Missing | Nullable::Null => Ok(()),
    }
}
