use dioxus::prelude::*;

use super::json::{Json, Object, parse};
use super::rich_text_view::RichTextViewError;
use crate::utils::safe_url::sanitize_url;
use crate::{ScrollAxis, ScrollableArea, ScrollableAreaRole};

#[derive(Clone, Copy)]
enum Content {
    Document,
    Inline,
    Link,
    List { is_check: bool },
    ListItem,
    Table,
    Row,
    Cell,
}

use Content::{Cell, Document, Inline, Link, List, ListItem, Row, Table};
use RichTextViewError::{InvalidDocument, InvalidJson, UnregisteredNode};

type Rendered = Result<Element, RichTextViewError>;

#[derive(Clone, PartialEq)]
pub(super) struct CodeHeader {
    pub(super) language: Option<String>,
    pub(super) source: String,
}

pub(super) fn render(value: &str) -> Result<(Element, Vec<CodeHeader>), RichTextViewError> {
    let json = parse(value).ok_or(InvalidJson)?;
    let root = json
        .object()
        .and_then(|doc| doc.get("root"))
        .and_then(Json::object)
        .ok_or(InvalidDocument)?;
    if text(root, "type") != Some("root") {
        return Err(InvalidDocument);
    }
    let mut headers = Vec::new();
    let elements = child_nodes(root)?
        .iter()
        .map(|child| render_node(child, Document, 0, Some(&mut headers)))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((rsx! { for element in elements { {element} } }, headers))
}

fn text<'a>(node: &'a Object, field: &str) -> Option<&'a str> {
    node.get(field).and_then(Json::string)
}

fn integer(node: &Object, field: &str) -> Option<i32> {
    node.get(field).and_then(Json::integer)
}

fn is_true(node: &Object, field: &str) -> bool {
    matches!(node.get(field), Some(Json::Bool(true)))
}

fn child_nodes(node: &Object) -> Result<&[Json], RichTextViewError> {
    node.get("children")
        .and_then(Json::array)
        .ok_or(InvalidDocument)
}

fn render_children(node: &Object, content: Content, depth: usize) -> Rendered {
    let children = child_nodes(node)?;
    let elements = children
        .iter()
        .map(|child| render_node(child, content, depth, None))
        .collect::<Result<Vec<_>, _>>()?;
    let needs_line_end = matches!(content, Inline)
        && children.last().is_none_or(|child| {
            child.object().and_then(|node| text(node, "type")) == Some("linebreak")
        });
    Ok(rsx! {
        for element in elements { {element} }
        if needs_line_end { br {} }
    })
}

fn render_node(
    value: &Json,
    parent: Content,
    depth: usize,
    headers: Option<&mut Vec<CodeHeader>>,
) -> Rendered {
    let node = value.object().ok_or(InvalidDocument)?;
    let kind = text(node, "type").ok_or(InvalidDocument)?;
    let children = |content| render_children(node, content, depth);
    let is_block = matches!(parent, Document | Cell);
    let is_inline = matches!(parent, Inline | Link | ListItem);
    let align = text(node, "format")
        .filter(|value| {
            matches!(
                *value,
                "left" | "right" | "center" | "justify" | "start" | "end"
            )
        })
        .map(|value| format!("text-align:{value};"));
    let direction = text(node, "direction").filter(|value| matches!(*value, "ltr" | "rtl"));
    Ok(match kind {
        "paragraph" | "heading" | "quote" if is_block => {
            let body = children(Inline)?;
            match kind {
                "paragraph" => rsx! { p { dir: direction, style: align, {body} } },
                "quote" => rsx! { blockquote { dir: direction, style: align, {body} } },
                _ => match text(node, "tag") {
                    Some("h1") => rsx! { h1 { dir: direction, style: align, {body} } },
                    Some("h2") => rsx! { h2 { dir: direction, style: align, {body} } },
                    Some("h3") => rsx! { h3 { dir: direction, style: align, {body} } },
                    Some("h4") => rsx! { h4 { dir: direction, style: align, {body} } },
                    Some("h5") => rsx! { h5 { dir: direction, style: align, {body} } },
                    Some("h6") => rsx! { h6 { dir: direction, style: align, {body} } },
                    _ => return Err(InvalidDocument),
                },
            }
        }
        "text" if is_inline => render_text(node)?,
        "tab" if is_inline => rsx! { "\t" },
        "linebreak" if is_inline => rsx! { br {} },
        "link" | "autolink" if matches!(parent, Inline | ListItem) => {
            render_link(node, kind, children(Link)?)?
        }
        "list" if is_block || matches!(parent, ListItem) => render_list(node, depth)?,
        "listitem" => match parent {
            List { is_check } => {
                let body = render_children(node, ListItem, depth + 1)?;
                let value = integer(node, "value");
                let checked = match node.get("checked") {
                    Some(Json::Bool(checked)) if is_check => Some(*checked),
                    _ => None,
                };
                rsx! {
                    li { value, "data-richtext-task": checked.map(|_| "true"),
                        if let Some(checked) = checked {
                            input { r#type: "checkbox", disabled: true, checked, aria_label: "Task status" }
                        }
                        {body}
                    }
                }
            }
            _ => return Err(InvalidDocument),
        },
        "horizontalrule" if is_block => rsx! { hr {} },
        "code" if is_block => render_code(node, headers)?,
        "table" if is_block => {
            let body = children(Table)?;
            let widths = node.get("colWidths").and_then(Json::array).map(|widths| {
                widths
                    .iter()
                    .map(|width| width.integer().filter(|n| *n > 0).map(|n| format!("{n}px")))
                    .collect::<Vec<_>>()
            });
            rsx! {
                ScrollableArea { label: "Table", axis: ScrollAxis::Inline, role: ScrollableAreaRole::Region, class: "astryx-rich-text__table-scroll",
                    table {
                        if let Some(widths) = widths {
                            colgroup { for width in widths { col { width } } }
                        }
                        tbody { {body} }
                    }
                }
            }
        }
        "tablerow" if matches!(parent, Table) => {
            let body = children(Row)?;
            rsx! { tr { {body} } }
        }
        "tablecell" if matches!(parent, Row) => {
            let body = children(Cell)?;
            let rowspan = integer(node, "rowSpan").filter(|value| *value > 1);
            let colspan = integer(node, "colSpan").filter(|value| *value > 1);
            let vertical_align = match text(node, "verticalAlign") {
                Some("bottom") => Some("vertical-align:bottom;"),
                _ => None,
            };
            let header = integer(node, "headerState").unwrap_or_default();
            if header != 0 {
                let scope = match header {
                    1 => Some("col"),
                    2 => Some("row"),
                    _ => None,
                };
                rsx! { th { scope, rowspan, colspan, style: vertical_align, {body} } }
            } else {
                rsx! { td { rowspan, colspan, style: vertical_align, {body} } }
            }
        }
        "astryx-markdown-extension" => {
            // Without the matching authoring extension, upstream exposes only source.
            let source = text(node, "source").unwrap_or_default();
            if text(node, "display") == Some("block") && (is_block || matches!(parent, ListItem)) {
                rsx! { div { class: "astryx-rich-text__extension", "{source}" } }
            } else if text(node, "display") != Some("block") && (is_inline || is_block) {
                rsx! { span { "{source}" } }
            } else {
                return Err(InvalidDocument);
            }
        }
        _ if is_registered(kind) => return Err(InvalidDocument),
        _ => return Err(UnregisteredNode),
    })
}

fn is_registered(kind: &str) -> bool {
    matches!(
        kind,
        "root"
            | "paragraph"
            | "heading"
            | "quote"
            | "text"
            | "tab"
            | "linebreak"
            | "link"
            | "autolink"
            | "list"
            | "listitem"
            | "horizontalrule"
            | "code"
            | "code-highlight"
            | "table"
            | "tablerow"
            | "tablecell"
            | "astryx-markdown-extension"
    )
}

fn render_code(node: &Object, headers: Option<&mut Vec<CodeHeader>>) -> Rendered {
    let language = text(node, "language").filter(|name| !name.is_empty() && *name != "plaintext");
    let mut source = String::new();
    let mut needs_line_end = true;
    let elements = child_nodes(node)?
        .iter()
        .map(|child| {
            let leaf = child.object().ok_or(InvalidDocument)?;
            needs_line_end = false;
            match text(leaf, "type").ok_or(InvalidDocument)? {
                "text" | "code-highlight" => {
                    source.push_str(text(leaf, "text").ok_or(InvalidDocument)?);
                    render_text(leaf)
                }
                "tab" => {
                    source.push('\t');
                    Ok(rsx! { "\t" })
                }
                "linebreak" => {
                    source.push('\n');
                    needs_line_end = true;
                    Ok(rsx! { br {} })
                }
                kind if is_registered(kind) => Err(InvalidDocument),
                _ => Err(UnregisteredNode),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    let header_index = headers.map(|headers| {
        let index = headers.len();
        headers.push(CodeHeader {
            language: language.map(str::to_owned),
            source,
        });
        index.to_string()
    });
    Ok(rsx! {
        div { class: "astryx-rich-text__code", "data-richtext-code": header_index,
            "data-language": language,
            if header_index.is_none() {
                if let Some(language) = language {
                    div { class: "astryx-rich-text__language", "{language}" }
                }
            }
            pre { code { "data-language": language,
                for element in elements { {element} }
                if needs_line_end { br {} }
            } }
        }
    })
}

fn render_list(node: &Object, depth: usize) -> Rendered {
    let kind = text(node, "listType").or_else(|| text(node, "tag"));
    let is_check = kind == Some("check");
    let marker = match (kind, depth % 3) {
        (Some("number" | "ol"), 0) => "decimal",
        (Some("number" | "ol"), 1) => "lower-alpha",
        (Some("number" | "ol"), _) => "lower-roman",
        (Some("bullet" | "ul" | "check"), 0) => "disc",
        (Some("bullet" | "ul" | "check"), 1) => "circle",
        (Some("bullet" | "ul" | "check"), _) => "square",
        _ => return Err(InvalidDocument),
    };
    let body = render_children(node, List { is_check }, depth)?;
    if matches!(kind, Some("number" | "ol")) {
        let start = integer(node, "start").filter(|start| *start != 1);
        Ok(rsx! { ol { start, list_style_type: marker, {body} } })
    } else {
        Ok(rsx! { ul { list_style_type: marker, {body} } })
    }
}

fn render_text(node: &Object) -> Rendered {
    let value = text(node, "text").ok_or(InvalidDocument)?;
    let format = integer(node, "format").unwrap_or_default();
    let mut body = rsx! { "{value}" };
    // Lexical TextNode format bits; do not forward arbitrary serialized styles.
    for bit in [1024, 512, 256, 128, 64, 32, 8, 2, 1, 16, 4] {
        if format & bit != 0 {
            body = match bit {
                1024 => rsx! { span { text_transform: "capitalize", {body} } },
                512 => rsx! { span { text_transform: "uppercase", {body} } },
                256 => rsx! { span { text_transform: "lowercase", {body} } },
                128 => rsx! { mark { {body} } },
                64 => rsx! { sup { {body} } },
                32 => rsx! { sub { {body} } },
                8 => rsx! { u { {body} } },
                2 if format & 1 == 0 => rsx! { em { {body} } },
                2 => body,
                1 => rsx! { strong { {body} } },
                16 => rsx! { code { class: "astryx-rich-text__inline-code", {body} } },
                _ => rsx! { del { {body} } },
            };
            if bit == 1 && format & 2 != 0 {
                body = rsx! { em { {body} } };
            }
        }
    }
    Ok(body)
}

fn render_link(node: &Object, kind: &str, body: Element) -> Rendered {
    let url = text(node, "url").ok_or(InvalidDocument)?;
    if kind == "autolink" && is_true(node, "isUnlinked") {
        return Ok(rsx! { span { {body} } });
    }
    let target = text(node, "target");
    let rel = text(node, "rel");
    let protected_rel = target
        .filter(|target| target.eq_ignore_ascii_case("_blank"))
        .map(|_| {
            let mut tokens: Vec<_> = rel
                .unwrap_or_default()
                .split_ascii_whitespace()
                .filter(|token| {
                    !["opener", "noopener", "noreferrer"]
                        .iter()
                        .any(|value| token.eq_ignore_ascii_case(value))
                })
                .collect();
            tokens.extend(["noopener", "noreferrer"]);
            tokens.join(" ")
        });
    let href = sanitize_url(url)
        .filter(|url| {
            // Lexical LinkNode permits relative references and only these schemes.
            let head = url.split(['/', '\\', '?', '#']).next().unwrap_or_default();
            head.split_once(':').is_none_or(|(scheme, _)| {
                ["http", "https", "mailto", "tel", "sms"]
                    .iter()
                    .any(|value| scheme.eq_ignore_ascii_case(value))
            })
        })
        .unwrap_or_else(|| "about:blank".to_string());
    Ok(
        rsx! { a { href, target, rel: protected_rel.as_deref().or(rel), title: text(node, "title"), {body} } },
    )
}
