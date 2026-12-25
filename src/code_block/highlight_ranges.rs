use std::fmt::Write;

use dioxus::prelude::*;

use super::tokenizer::CodeTokenKind;

#[cfg(target_arch = "wasm32")]
mod browser;

/// How Code Block paints highlighted tokens.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CodeBlockHighlightMode {
    /// Use native ranges where supported and reliable; otherwise use spans.
    #[default]
    Auto,
    /// Prefer native CSS highlights even on Safari. Unsupported renderers use spans.
    Ranges,
    /// Always use styled spans. Diff blocks also use spans regardless of mode.
    Spans,
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum HighlightSupport {
    #[default]
    Unavailable,
    #[cfg(target_arch = "wasm32")]
    RangesOnly,
    #[cfg(target_arch = "wasm32")]
    Auto,
}

impl HighlightSupport {
    pub(super) fn use_ranges(self, mode: CodeBlockHighlightMode) -> bool {
        if mode == CodeBlockHighlightMode::Spans {
            return false;
        }
        match self {
            Self::Unavailable => false,
            #[cfg(target_arch = "wasm32")]
            Self::RangesOnly => mode == CodeBlockHighlightMode::Ranges,
            #[cfg(target_arch = "wasm32")]
            Self::Auto => true,
        }
    }
}

#[component]
pub(super) fn CodeHighlightObserver(
    code_node: Signal<Option<MountedEvent>>,
    support: Signal<HighlightSupport>,
) -> Element {
    #[cfg(target_arch = "wasm32")]
    browser::use_ranges(code_node, support);
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (code_node, support);
    rsx! {}
}

pub(super) fn range_spec(tokens: &[(Option<CodeTokenKind>, &str)]) -> Option<String> {
    // Browser Range offsets count UTF-16 units, not Rust's UTF-8 bytes.
    let mut spec = String::new();
    let mut offset = 0;
    for &(kind, text) in tokens {
        let end = offset + text.encode_utf16().count();
        if let Some(kind) = kind {
            let _ = write!(spec, "{}:{offset}:{end};", kind.as_str());
        }
        offset = end;
    }
    (!spec.is_empty()).then_some(spec)
}

#[cfg(test)]
mod tests {
    use super::{CodeTokenKind, range_spec};

    #[test]
    fn range_coordinates_count_surrogate_pairs_and_unstyled_text() {
        let tokens = [
            (None, "😀 "),
            (Some(CodeTokenKind::Keyword), "let"),
            (None, " π = "),
            (Some(CodeTokenKind::String), "\"𐐷\""),
        ];
        assert_eq!(
            range_spec(&tokens).as_deref(),
            Some("keyword:3:6;string:11:15;")
        );
        assert_eq!(range_spec(&[(None, "😀")]), None);
    }
}
