use validator::ValidationError;
use zerpto_core::http::nullable::Nullable;

use super::check_category_id::check_category_id;

pub(super) fn check_nullable_category_id(value: &Nullable<String>) -> Result<(), ValidationError> {
    match value {
        Nullable::Value(text) => check_category_id(text),
        Nullable::Missing | Nullable::Null => Ok(()),
    }
}
