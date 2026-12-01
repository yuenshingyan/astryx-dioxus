use std::fmt;

use dioxus::prelude::*;

use super::code_block_header::CodeBlockHeaders;
use super::editor_extensions::{RichTextMarkdownExtension, RichTextNode};
use super::editor_nodes::render;
use crate::CodeLanguage;

#[derive(Clone)]
struct ViewNamespace(String);

/// Returns the namespace of the nearest read-only view, or `None` outside one.
/// Use in a view plugin or a component mounted by a node renderer.
pub fn use_rich_text_view_namespace() -> Option<String> {
    try_consume_context::<ViewNamespace>().map(|namespace| namespace.0)
}

/// Why a persisted Lexical document could not be rendered. Does not include
/// document content; callers may report it without disclosing stored text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RichTextViewError {
    /// Malformed JSON or a document exceeding the decoder's nesting limit.
    InvalidJson,
    /// The serialized tree does not match the schema or could not be rendered.
    InvalidDocument,
    /// A serialized node type is in neither the default nor caller registry.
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
    /// Custom node renderers matching the schema that authored the value.
    #[props(default)]
    nodes: Vec<RichTextNode>,
    /// Adapters for the Markdown plugins used to author the stored nodes.
    #[props(default)]
    markdown_extensions: Vec<RichTextMarkdownExtension>,
    /// Shared CodeBlock language values for resolving stored fence labels.
    /// When several entries claim an identifier, the last one wins.
    #[props(default)]
    code_languages: Vec<CodeLanguage>,
    /// Read-only plugins mounted after the document and its built-in controls.
    #[props(default = rsx! {})]
    plugins: Element,
    /// Namespace available to components mounted inside the view.
    #[props(default = "astryx-view".to_owned())]
    namespace: String,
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
    rsx! {
        div { class: "astryx-rich-text-view {class}", style, ..attributes,
            RichTextComposer {
                key: "{namespace}", namespace, value, nodes, markdown_extensions, code_languages,
                plugins, on_parse_error, error_fallback,
            }
        }
    }
}

#[component]
fn RichTextComposer(
    namespace: String,
    value: String,
    nodes: Vec<RichTextNode>,
    markdown_extensions: Vec<RichTextMarkdownExtension>,
    code_languages: Vec<CodeLanguage>,
    plugins: Element,
    #[props(!optional)] on_parse_error: Option<EventHandler<RichTextViewError>>,
    error_fallback: Element,
) -> Element {
    use_context_provider(|| ViewNamespace(namespace));
    let rendered =
        render(&value, &nodes, &markdown_extensions, &code_languages).and_then(|document| {
            if plugins.is_err() {
                Err(RichTextViewError::InvalidDocument)
            } else {
                Ok(document)
            }
        });
    let error = rendered.as_ref().err().copied();
    use_effect(use_reactive((&value, &error), move |(_, error)| {
        if let (Some(callback), Some(error)) = (on_parse_error, error) {
            callback.call(error);
        }
    }));
    let Ok((content, headers)) = rendered else {
        return error_fallback;
    };
    rsx! {
        ErrorBoundary {
            handle_error: move |errors: ErrorContext| rsx! {
                RichTextRenderFailure {
                    value: value.clone(), errors, on_parse_error, error_fallback: error_fallback.clone(),
                }
            },
            div { class: "astryx-rich-text__document", contenteditable: "false", {content} }
            // Keep copy controls and plugins after the document in tab order.
            if !headers.is_empty() {
                CodeBlockHeaders { headers }
            }
            {plugins}
        }
    }
}

#[component]
fn RichTextRenderFailure(
    value: String,
    errors: ErrorContext,
    #[props(!optional)] on_parse_error: Option<EventHandler<RichTextViewError>>,
    error_fallback: Element,
) -> Element {
    let failed_value = use_hook(|| value.clone());
    use_effect(use_reactive((&value,), move |(value,)| {
        if value != failed_value {
            // A corrected document may recover without remounting plugins on every edit.
            errors.clear_errors();
        } else if let Some(callback) = on_parse_error {
            callback.call(RichTextViewError::InvalidDocument);
        }
    }));
    error_fallback
}
