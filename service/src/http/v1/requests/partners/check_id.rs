use validator::ValidationError;
use zerpto_core::{http::ids::ApiIds, validation::failure};

/// An API id with `prefix`, when one is given. A blank one is read as none.
/// Whether the record exists is not checked here.
pub(super) fn check_id(
    value: &str,
    prefix: &str,
    code: &'static str,
    message: &'static str,
) -> Result<(), ValidationError> {
    let value = value.trim();
    if value.is_empty() || ApiIds::new(prefix).parse(value).is_some() {
        Ok(())
    } else {
        Err(failure(code, message))
    }
}
