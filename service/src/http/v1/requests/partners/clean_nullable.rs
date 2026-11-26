use zerpto_core::http::nullable::Nullable;

/// A text field of a `PATCH` body, trimmed (and lowercased for an email, when
/// `lowercase` is set). A blank value clears the field, like `null`.
pub(super) fn clean_nullable(value: Nullable<String>, lowercase: bool) -> Nullable<String> {
    match value {
        Nullable::Value(text) => {
            let text = text.trim();
            if text.is_empty() {
                Nullable::Null
            } else if lowercase {
                Nullable::Value(text.to_lowercase())
            } else {
                Nullable::Value(text.to_string())
            }
        }
        other => other,
    }
}
