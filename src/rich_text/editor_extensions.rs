use dioxus::prelude::*;

use super::json::Json;
use crate::TextDisplay;

/// A borrowed field in a custom serialized Lexical node.
#[derive(Clone, Copy)]
pub struct RichTextNodeValue<'a>(pub(super) &'a Json);

impl<'a> RichTextNodeValue<'a> {
    /// Reads an object field without coercing its type.
    pub fn get(self, key: &str) -> Option<Self> {
        self.0.object()?.get(key).map(Self)
    }

    /// Reads an array entry without coercing its type.
    pub fn at(self, index: usize) -> Option<Self> {
        self.0.array()?.get(index).map(Self)
    }

    /// Reads a JSON string.
    pub fn as_str(self) -> Option<&'a str> {
        self.0.string()
    }

    /// Reads a JSON number.
    pub fn as_number(self) -> Option<f64> {
        match self.0 {
            Json::Number(value) => Some(*value),
            _ => None,
        }
    }

    /// Reads a JSON boolean.
    pub fn as_bool(self) -> Option<bool> {
        match self.0 {
            Json::Bool(value) => Some(*value),
            _ => None,
        }
    }

    /// Tests for an explicit JSON null rather than an omitted field.
    pub fn is_null(self) -> bool {
        matches!(self.0, Json::Null)
    }
}

/// A renderer for one version of an authoring application's custom node schema.
#[derive(Clone)]
pub struct RichTextNode {
    /// Lexical's serialized `type`; built-in types cannot be overridden.
    pub kind: String,
    /// The serialized `version` accepted by this registration.
    pub version: i32,
    /// Whether the node's optional `children` hold block or inline content.
    pub children_display: TextDisplay,
    /// Validate custom fields and build markup from the node and rendered children.
    /// Return an error for mismatched data. Mount components to use Dioxus hooks.
    pub render: fn(RichTextNodeValue<'_>, Element) -> Element,
}

impl PartialEq for RichTextNode {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind
            && self.version == other.version
            && self.children_display == other.children_display
            && std::ptr::fn_addr_eq(self.render, other.render)
    }
}

/// Source and expected identity of a persisted Markdown extension node.
#[derive(Clone, Copy)]
pub struct RichTextMarkdownSource<'a> {
    /// The extension's authored node name, distinct from its plugin name.
    pub name: &'a str,
    /// Whether the authored syntax is inline or block content.
    pub display: TextDisplay,
    /// Exact Markdown source to reparse, rather than trusting persisted plugin data.
    pub source: &'a str,
}

/// A read-only adapter to the parser and renderer of an authoring Markdown plugin.
#[derive(Clone)]
pub struct RichTextMarkdownExtension {
    /// The serialized `plugin` name.
    pub plugin: String,
    /// The serialized `apiVersion` accepted by this adapter.
    pub api_version: i32,
    /// Reparse the source and render it only if it produces exactly the named
    /// node with the given display and source. Return `None` to show literal
    /// source, or `Some(Err(...))` for a render failure. Mount components to use hooks.
    pub render: fn(RichTextMarkdownSource<'_>) -> Option<Element>,
}

impl PartialEq for RichTextMarkdownExtension {
    fn eq(&self, other: &Self) -> bool {
        self.plugin == other.plugin
            && self.api_version == other.api_version
            && std::ptr::fn_addr_eq(self.render, other.render)
    }
}
