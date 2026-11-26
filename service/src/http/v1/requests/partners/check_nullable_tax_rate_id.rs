use validator::ValidationError;
use zerpto_core::http::nullable::Nullable;

use super::check_tax_rate_id::check_tax_rate_id;

pub(super) fn check_nullable_tax_rate_id(value: &Nullable<String>) -> Result<(), ValidationError> {
    match value {
        Nullable::Value(text) => check_tax_rate_id(text),
        Nullable::Missing | Nullable::Null => Ok(()),
    }
}
