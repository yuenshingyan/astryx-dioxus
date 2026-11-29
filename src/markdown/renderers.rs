use dioxus::prelude::*;

use crate::{CitationSource, CitationVariant, HeadingLevel, TextDisplay};

/// Optional replacements for built-in Markdown parts. Return a Dioxus child
/// component when the renderer needs hooks; the callback itself is a render function.
#[derive(Clone, Default, PartialEq)]
pub struct MarkdownComponents {
    /// Fenced code, before the default highlighted and copyable block.
    pub code: Option<Callback<MarkdownCodeRenderProps, Element>>,
    /// Literal text of an inline code span.
    pub inline_code: Option<Callback<String, Element>>,
    /// Enables math parsing. The caller owns typesetting and accessibility.
    pub math: Option<Callback<MarkdownMathRenderProps, Element>>,
    /// Replaces normal link rendering and `on_link_click` for accepted destinations.
    pub link: Option<Callback<MarkdownLinkRenderProps, Element>>,
    /// Semantic heading with the level offset already applied.
    pub heading: Option<Callback<MarkdownHeadingRenderProps, Element>>,
    /// Rendered content of a paragraph.
    pub paragraph: Option<Callback<Element, Element>>,
    /// An image with an accepted destination.
    pub image: Option<Callback<MarkdownImageRenderProps, Element>>,
    /// Rendered blocks of a blockquote.
    pub blockquote: Option<Callback<Element, Element>>,
    /// Thematic break.
    pub hr: Option<Callback<(), Element>>,
    /// Render a resolved source at its first-appearance number.
    pub citation: Option<Callback<MarkdownCitationRenderProps, Element>>,
}

/// Inputs to a fenced code renderer.
#[derive(Clone, PartialEq)]
pub struct MarkdownCodeRenderProps {
    /// Literal fenced content.
    pub code: String,
    /// Language identifier from the fence, if present (including any `diff-` prefix).
    pub language: Option<String>,
}

/// Inputs to the opt-in math renderer.
#[derive(Clone, PartialEq)]
pub struct MarkdownMathRenderProps {
    /// Raw expression, without the dollar delimiters.
    pub value: String,
    /// Whether the expression occupied an inline span or a standalone block.
    pub display: TextDisplay,
}

/// Inputs to a Markdown link renderer.
#[derive(Clone, PartialEq)]
pub struct MarkdownLinkRenderProps {
    /// Validated, normalized destination.
    pub href: String,
    /// Rendered link label.
    pub children: Element,
}

/// Inputs to a Markdown heading renderer.
#[derive(Clone, PartialEq)]
pub struct MarkdownHeadingRenderProps {
    /// Effective semantic level, capped at h6.
    pub level: HeadingLevel,
    /// Rendered heading label.
    pub children: Element,
}

/// Inputs to a Markdown image renderer.
#[derive(Clone, PartialEq)]
pub struct MarkdownImageRenderProps {
    /// Validated, normalized source URL.
    pub src: String,
    /// Plain-text alternative.
    pub alt: String,
}

/// Inputs to a resolved citation renderer.
#[derive(Clone, PartialEq)]
pub struct MarkdownCitationRenderProps {
    /// Source metadata, with rejected URLs removed.
    pub source: CitationSource,
    /// One-based number in document reading order.
    pub number: u32,
    /// Requested citation presentation.
    pub variant: CitationVariant,
}
