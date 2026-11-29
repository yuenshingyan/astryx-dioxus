use std::fmt;

use dioxus::prelude::*;

use super::code_block_header::CodeBlockHeaders;
use super::editor_nodes::render;

/// Why a persisted Lexical document could not be rendered. Does not include
/// document content; callers may report it without disclosing stored text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RichTextViewError {
    /// Malformed JSON or a document exceeding the decoder's nesting limit.
    InvalidJson,
    /// The JSON does not describe a supported Lexical editor-state tree.
    InvalidDocument,
    /// A serialized node type is not in the default registry.
    UnregisteredNode,
}

impl fmt::Display for RichTextViewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidJson => "Lexical value is not valid JSON within the nesting limit",
            Self::InvalidDocument => "Lexical value has an invalid document structure",
            Self::UnregisteredNode => "Lexical value contains an unregistered node type",
        })
    }
}

impl std::error::Error for RichTextViewError {}

/// Renders persisted Lexical editor-state JSON as read-only document content.
/// Pass `JSON.stringify(editorState.toJSON())`, not Markdown or HTML.
#[component]
pub fn RichTextView(
    /// Serialized Lexical editor state. Changes replace the displayed document.
    value: String,
    /// Called after commit for each failed value, not during rendering.
    #[props(default)]
    on_parse_error: Option<EventHandler<RichTextViewError>>,
    /// Content shown instead of the document on failure; empty by default.
    #[props(default = rsx! {})]
    error_fallback: Element,
    /// Caller classes on the view root.
    #[props(default)]
    class: String,
    /// Caller inline styles on the root.
    #[props(default)]
    style: String,
    /// Caller-owned attributes of the outer document container.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    let rendered = render(&value);
    let error = rendered.as_ref().err().copied();
    use_effect(use_reactive((&value, &error), move |(_, error)| {
        if let (Some(callback), Some(error)) = (on_parse_error, error) {
            callback.call(error);
        }
    }));
    rsx! {
        div { class: "astryx-rich-text-view {class}", style, ..attributes,
            match rendered {
                Ok((content, headers)) => rsx! {
                    div { class: "astryx-rich-text__document", contenteditable: "false", {content} }
                    // Keep copy controls outside and after the document, as in the view plugin.
                    if !headers.is_empty() {
                        CodeBlockHeaders { headers }
                    }
                },
                Err(_) => error_fallback,
            }
        }
    }
}
