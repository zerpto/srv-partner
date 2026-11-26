use validator::ValidationError;
use zerpto_core::http::nullable::Nullable;

use super::check_account_id::check_account_id;

pub(super) fn check_nullable_account_id(value: &Nullable<String>) -> Result<(), ValidationError> {
    match value {
        Nullable::Value(text) => check_account_id(text),
        Nullable::Missing | Nullable::Null => Ok(()),
    }
}
