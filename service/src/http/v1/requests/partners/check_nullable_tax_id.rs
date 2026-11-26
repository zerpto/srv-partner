use validator::ValidationError;
use zerpto_core::http::nullable::Nullable;

use super::check_tax_id::check_tax_id;

pub(super) fn check_nullable_tax_id(value: &Nullable<String>) -> Result<(), ValidationError> {
    match value {
        Nullable::Value(tax_id) => check_tax_id(tax_id),
        Nullable::Missing | Nullable::Null => Ok(()),
    }
}
