use crate::utils::safe_url::sanitize_url;

// Markdown refuses every data URL, even those accepted by navigation alone.
pub(super) fn markdown_url(value: &str) -> Option<String> {
    sanitize_url(value).filter(|normalized| {
        !normalized
            .get(..5)
            .is_some_and(|prefix| prefix.eq_ignore_ascii_case("data:"))
    })
}
