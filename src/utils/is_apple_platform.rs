// Shared original owner for Kbd/useHotkeys platform classification.
// Adapted from Astryx utils/isApplePlatform.ts. See THIRD_PARTY_NOTICES.md.

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsValue;
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::Reflect;
#[cfg(target_arch = "wasm32")]
use web_sys::{Window, window};

/// Whether the current browser uses the Apple shortcut modifier.
#[cfg(target_arch = "wasm32")]
pub(crate) fn is_apple_platform() -> bool {
    window().is_some_and(|window| read_platform(&window).unwrap_or(false))
}

/// Native renderers have no browser navigator to query.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn is_apple_platform() -> bool {
    false
}

#[cfg(target_arch = "wasm32")]
fn read_platform(window: &Window) -> Result<bool, JsValue> {
    let navigator = Reflect::get(window.as_ref(), &JsValue::from_str("navigator"))?;
    if !navigator.is_object() {
        return Ok(false);
    }

    let platform_key = JsValue::from_str("platform");
    let data = Reflect::get(&navigator, &JsValue::from_str("userAgentData"))?;
    if data.is_object()
        && let Some(named) = Reflect::get(&data, &platform_key)?.as_string()
        && let Some(is_apple) = classify_client_hint(&named)
    {
        return Ok(is_apple);
    }

    let platform = Reflect::get(&navigator, &platform_key)?.as_string();
    Ok(platform.as_deref().is_some_and(is_legacy_apple_platform))
}

#[cfg(any(target_arch = "wasm32", test))]
fn classify_client_hint(named: &str) -> Option<bool> {
    // Client Hints override the legacy platform only when they supply a name.
    let named = named.trim_matches(|character: char| {
        (character.is_whitespace() && character != '\u{85}') || character == '\u{feff}'
    });
    if named.is_empty() || named.to_lowercase() == "unknown" {
        return None;
    }
    Some(
        named
            .as_bytes()
            .windows(3)
            .any(|part| part.eq_ignore_ascii_case(b"mac")),
    )
}

#[cfg(any(target_arch = "wasm32", test))]
fn is_legacy_apple_platform(platform: &str) -> bool {
    // Desktop-mode iPads already report MacIntel; no touch-point heuristic is needed.
    ["Mac", "iPhone", "iPad", "iPod"]
        .into_iter()
        .any(|name| platform.contains(name))
}

#[cfg(test)]
mod tests {
    use super::{classify_client_hint, is_legacy_apple_platform};

    #[test]
    fn a_named_client_hint_overrides_the_legacy_platform_except_when_blank_or_unknown() {
        for (named, expected) in [
            ("\u{feff} mAcOS\u{a0}", Some(true)),
            ("Windows", Some(false)),
            ("iOS", Some(false)),
            ("\t\u{feff} ", None),
            (" UnKnOwN ", None),
            ("\u{85}", Some(false)),
        ] {
            assert_eq!(classify_client_hint(named), expected, "{named:?}");
        }
    }

    #[test]
    fn legacy_platform_matching_preserves_the_original_case_sensitive_substrings() {
        for name in ["MacIntel", "iPhone", "iPad", "iPod touch"] {
            assert!(is_legacy_apple_platform(name), "{name}");
        }
        for name in ["", "Win32", "Linux x86_64", "macOS", "IPad"] {
            assert!(!is_legacy_apple_platform(name), "{name}");
        }
    }
}
