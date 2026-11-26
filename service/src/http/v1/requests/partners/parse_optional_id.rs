use uuid::Uuid;
use zerpto_core::http::ids::ApiIds;

/// The id of a checked optional field; blank is none.
pub(super) fn parse_optional_id(value: Option<&str>, prefix: &str) -> Option<Uuid> {
    value.and_then(|id| ApiIds::new(prefix).parse(id.trim()))
}
