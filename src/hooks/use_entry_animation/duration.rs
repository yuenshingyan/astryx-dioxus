pub(super) fn milliseconds(text: &str) -> Option<f64> {
    let (value, scale) = text
        .strip_suffix("ms")
        .map(|value| (value, 1.0))
        .or_else(|| text.strip_suffix('s').map(|value| (value, 1000.0)))?;
    let mut parts = value.split('.');
    let integer = parts.next()?;
    let fraction = parts.next();
    if parts.next().is_some()
        || !integer.bytes().all(|byte| byte.is_ascii_digit())
        || fraction
            .is_some_and(|part| part.is_empty() || !part.bytes().all(|byte| byte.is_ascii_digit()))
        || (integer.is_empty() && fraction.is_none())
    {
        return None;
    }
    value.parse::<f64>().ok().map(|value| value * scale)
}

#[cfg(test)]
mod tests {
    use super::milliseconds;

    #[test]
    fn accepts_only_the_source_decimal_time_grammar() {
        for (text, expected) in [
            ("0ms", 0.0),
            ("001.5ms", 1.5),
            (".25s", 250.0),
            ("2s", 2000.0),
        ] {
            assert_eq!(milliseconds(text), Some(expected), "{text}");
        }
        for text in [
            "",
            "ms",
            "s",
            ".s",
            "1.s",
            "-1ms",
            "+1s",
            "1e3ms",
            "1.2.3s",
            "var(--time)",
            "1 ms",
            "NaNs",
        ] {
            assert_eq!(milliseconds(text), None, "{text}");
        }
    }
}
