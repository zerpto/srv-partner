/// Whether `value` is an E.164 number: `+`, a first digit 1 to 9, then 7 to 14 more digits
/// (`^\+[1-9][0-9]{7,14}$`). Nothing is trimmed: the caller trims first.
#[must_use]
pub fn is_e164(value: &str) -> bool {
    let Some(digits) = value.strip_prefix('+') else {
        return false;
    };
    (8..=15).contains(&digits.len())
        && digits.bytes().all(|byte| byte.is_ascii_digit())
        && !digits.starts_with('0')
}

#[cfg(test)]
mod tests {
    use super::is_e164;

    #[test]
    fn accepts_e164_only() {
        for good in [
            "+6281234567890",
            "+622157901200",
            "+12025550123",
            "+12345678",
        ] {
            assert!(is_e164(good), "{good}");
        }
        for bad in [
            "",
            "+",
            "081234567890",
            "+62 21 5790 1200",
            "+0812345678",
            "+1234567",
            "+1234567890123456",
            "+62-21-5790",
            "6281234567890",
            "+62abc12345",
            " +6281234567890",
        ] {
            assert!(!is_e164(bad), "{bad}");
        }
    }
}
