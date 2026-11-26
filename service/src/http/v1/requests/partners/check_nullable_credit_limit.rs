use validator::ValidationError;
use zerpto_core::http::nullable::Nullable;

use super::check_credit_limit::check_credit_limit;

pub(super) fn check_nullable_credit_limit(value: &Nullable<String>) -> Result<(), ValidationError> {
    match value {
        Nullable::Value(text) => check_credit_limit(text),
        Nullable::Missing | Nullable::Null => Ok(()),
    }
}
