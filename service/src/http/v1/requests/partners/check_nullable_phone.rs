use validator::ValidationError;
use zerpto_core::http::nullable::Nullable;

use super::check_phone::check_phone;

/// Only a phone that is sent is checked: a `PATCH` without one leaves an old value as saved.
pub(super) fn check_nullable_phone(value: &Nullable<String>) -> Result<(), ValidationError> {
    match value {
        Nullable::Value(phone) => check_phone(phone),
        Nullable::Missing | Nullable::Null => Ok(()),
    }
}
