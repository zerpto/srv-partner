use uuid::Uuid;
use zerpto_core::http::{ids::ApiIds, nullable::Nullable};

/// The id of a checked `PATCH` field; `null` and blank clear it.
pub(super) fn parse_nullable_id(value: Nullable<String>, prefix: &str) -> Nullable<Uuid> {
    match value {
        Nullable::Missing => Nullable::Missing,
        Nullable::Null => Nullable::Null,
        Nullable::Value(id) => ApiIds::new(prefix)
            .parse(id.trim())
            .map_or(Nullable::Null, Nullable::Value),
    }
}
