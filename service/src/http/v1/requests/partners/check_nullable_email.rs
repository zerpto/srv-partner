use validator::ValidationError;
use zerpto_core::http::nullable::Nullable;

use super::check_email::check_email;

pub(super) fn check_nullable_email(value: &Nullable<String>) -> Result<(), ValidationError> {
    match value {
        Nullable::Value(email) => check_email(email),
        Nullable::Missing | Nullable::Null => Ok(()),
    }
}
