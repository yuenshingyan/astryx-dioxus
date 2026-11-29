use std::fmt::Write;

use dioxus::prelude::*;

use super::tokenizer::CodeTokenKind;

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
    RangesOnly,
    Auto,
}

impl HighlightSupport {
    pub(super) fn use_ranges(self, mode: CodeBlockHighlightMode) -> bool {
        matches!(
            (self, mode),
            (
                Self::Auto,
                CodeBlockHighlightMode::Auto | CodeBlockHighlightMode::Ranges
            ) | (Self::RangesOnly, CodeBlockHighlightMode::Ranges)
        )
    }
}

#[component]
pub(super) fn CodeHighlightObserver(id: String, support: Signal<HighlightSupport>) -> Element {
    let mut support = support;
    let mut observer = use_signal(|| None::<document::Eval>);
    use_effect(move || {
        let mut eval = document::eval(include_str!("highlight_ranges.js"));
        if eval.send(&id).is_err() {
            return;
        }
        observer.set(Some(eval));
        spawn(async move {
            if let Ok(mode) = eval.recv::<String>().await {
                support.set(match mode.as_str() {
                    "auto" => HighlightSupport::Auto,
                    "ranges" => HighlightSupport::RangesOnly,
                    _ => HighlightSupport::Unavailable,
                });
            }
        });
    });
    use_drop(move || {
        if let Some(eval) = *observer.peek() {
            let _ = eval.send(());
        }
    });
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
