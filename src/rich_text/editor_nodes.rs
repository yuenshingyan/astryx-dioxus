use dioxus::prelude::*;

use super::editor_extensions::{
    RichTextMarkdownExtension, RichTextMarkdownSource, RichTextNode, RichTextNodeValue,
};
use super::json::{Json, Object, parse};
use super::rich_text_view::RichTextViewError;
use crate::utils::safe_url::sanitize_url;
use crate::{CodeLanguage, ScrollAxis, ScrollableArea, ScrollableAreaRole, TextDisplay};

#[derive(Clone, Copy)]
enum Content<'a> {
    Document,
    Inline,
    Link,
    List { is_check: bool },
    ListItem,
    Row { floors: &'a [usize] },
    TableCell { floor: Option<usize> },
    Cell,
}

use Content::{Cell, Document, Inline, Link, List, ListItem, Row, TableCell};
use RichTextViewError::{InvalidDocument, InvalidJson, UnregisteredNode};

type Rendered = Result<Element, RichTextViewError>;

#[derive(Clone, PartialEq)]
pub(super) struct CodeHeader {
    pub(super) language: Option<String>,
    pub(super) label: Option<String>,
    pub(super) source: String,
}

#[derive(Clone, Copy)]
struct Registry<'a> {
    nodes: &'a [RichTextNode],
    extensions: &'a [RichTextMarkdownExtension],
    code_languages: &'a [CodeLanguage],
}

impl Registry<'_> {
    fn contains(self, kind: &str) -> bool {
        is_registered(kind) || self.nodes.iter().any(|entry| entry.kind == kind)
    }
}

pub(super) fn render(
    value: &str,
    nodes: &[RichTextNode],
    extensions: &[RichTextMarkdownExtension],
    code_languages: &[CodeLanguage],
) -> Result<(Element, Vec<CodeHeader>), RichTextViewError> {
    let registry = Registry {
        nodes,
        extensions,
        code_languages,
    };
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
        .map(|child| render_node(child, Document, 0, Some(&mut headers), registry))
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

fn render_children(
    node: &Object,
    content: Content<'_>,
    depth: usize,
    registry: Registry<'_>,
) -> Rendered {
    let children = child_nodes(node)?;
    let elements = children
        .iter()
        .enumerate()
        .map(|(index, child)| {
            let parent = match content {
                Row { floors } => TableCell {
                    floor: floors.get(index).copied(),
                },
                _ => content,
            };
            render_node(child, parent, depth, None, registry)
        })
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
    parent: Content<'_>,
    depth: usize,
    headers: Option<&mut Vec<CodeHeader>>,
    registry: Registry<'_>,
) -> Rendered {
    let node = value.object().ok_or(InvalidDocument)?;
    let kind = text(node, "type").ok_or(InvalidDocument)?;
    let children = |content| render_children(node, content, depth, registry);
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
        "list" if is_block || matches!(parent, ListItem) => render_list(node, depth, registry)?,
        "listitem" => match parent {
            List { is_check } => {
                let body = render_children(node, ListItem, depth + 1, registry)?;
                let value = integer(node, "value");
                let state = node.get("$").and_then(Json::object);
                let checked = if state.is_some_and(|state| is_true(state, "astryxTask")) {
                    Some(state.is_some_and(|state| is_true(state, "astryxTaskChecked")))
                } else {
                    is_check.then(|| is_true(node, "checked"))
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
        "code" if is_block => render_code(node, headers, registry)?,
        "table" if is_block => {
            let rows = child_nodes(node)?;
            let floors = if headers.is_some() {
                table_column_floors(rows)
            } else {
                Vec::new()
            };
            let body = rows
                .iter()
                .enumerate()
                .map(|(index, row)| {
                    let row = row.object().ok_or(InvalidDocument)?;
                    match text(row, "type") {
                        Some("tablerow") => {
                            let floors = if index == 0 { &floors[..] } else { &[] };
                            let body = render_children(row, Row { floors }, depth, registry)?;
                            Ok(rsx! { tr { {body} } })
                        }
                        Some(kind) if !registry.contains(kind) => Err(UnregisteredNode),
                        _ => Err(InvalidDocument),
                    }
                })
                .collect::<Result<Vec<_>, _>>()?;
            let widths = node.get("colWidths").and_then(Json::array).map(|widths| {
                widths
                    .iter()
                    .map(|width| width.integer().filter(|n| *n > 0).map(|n| format!("{n}px")))
                    .collect::<Vec<_>>()
            });
            // The viewport is only named once overflow is measured.
            let label = "Table";
            rsx! {
                ScrollableArea { label: label.to_owned(), axis: ScrollAxis::Inline, role: ScrollableAreaRole::Region, class: "astryx-rich-text__table-scroll",
                    table { "aria-label": label,
                        if let Some(widths) = widths {
                            colgroup { for width in widths { col { width } } }
                        }
                        tbody { for row in body { {row} } }
                    }
                }
            }
        }
        "tablecell" => {
            let TableCell { floor } = parent else {
                return Err(InvalidDocument);
            };
            let body = children(Cell)?;
            let rowspan = integer(node, "rowSpan").filter(|value| *value > 1);
            let colspan = integer(node, "colSpan").filter(|value| *value > 1);
            let vertical_align = if text(node, "verticalAlign") == Some("bottom") {
                "vertical-align:bottom;"
            } else {
                ""
            };
            let style = floor.map_or_else(
                || (!vertical_align.is_empty()).then(|| vertical_align.to_owned()),
                |floor| Some(format!("{vertical_align}min-inline-size:{floor}ch;")),
            );
            let header = integer(node, "headerState").unwrap_or_default();
            if header != 0 {
                let scope = match header {
                    1 => Some("col"),
                    2 => Some("row"),
                    _ => None,
                };
                rsx! { th { scope, rowspan, colspan, style, {body} } }
            } else {
                rsx! { td { rowspan, colspan, style, {body} } }
            }
        }
        "astryx-markdown-extension" => {
            let display = if text(node, "display") == Some("block") {
                TextDisplay::Block
            } else {
                TextDisplay::Inline
            };
            if display == TextDisplay::Block && (is_block || matches!(parent, ListItem)) {
                let body = render_extension(node, display, registry.extensions)?;
                rsx! { div { class: "astryx-rich-text__extension", {body} } }
            } else if display == TextDisplay::Inline && (is_inline || is_block) {
                let body = render_extension(node, display, registry.extensions)?;
                rsx! { span { {body} } }
            } else {
                return Err(InvalidDocument);
            }
        }
        _ if is_registered(kind) => return Err(InvalidDocument),
        _ => return render_custom(value, node, kind, parent, depth, registry),
    })
}

fn table_column_floors(rows: &[Json]) -> Vec<usize> {
    let mut lengths = rows.iter().map(|row| {
        row.object()
            .and_then(|row| child_nodes(row).ok())
            .unwrap_or_default()
            .iter()
            .map(lexical_text_len)
    });
    let Some(header) = lengths.next() else {
        return Vec::new();
    };
    let header: Vec<_> = header.collect();
    let mut longest = header.clone();
    for row in lengths {
        for (max, length) in longest.iter_mut().zip(row) {
            *max = (*max).max(length);
        }
    }
    header
        .into_iter()
        .zip(longest)
        .map(|(header, longest)| {
            // Match the shared editor/Markdown rule: two lines, a capped single-line
            // header, and a bounded floor so short columns can still fit.
            longest.div_ceil(2).max(header.min(20)).clamp(4, 24)
        })
        .collect()
}

fn lexical_text_len(value: &Json) -> usize {
    let Some(node) = value.object() else {
        return 0;
    };
    match text(node, "type") {
        Some("text" | "code-highlight") => text(node, "text")
            .unwrap_or_default()
            .encode_utf16()
            .count(),
        Some("tab" | "linebreak") => 1,
        Some("astryx-markdown-extension") => text(node, "source")
            .unwrap_or_default()
            .encode_utf16()
            .count(),
        _ => child_nodes(node)
            .unwrap_or_default()
            .iter()
            .map(lexical_text_len)
            .sum(),
    }
}

fn render_custom(
    value: &Json,
    node: &Object,
    kind: &str,
    parent: Content<'_>,
    depth: usize,
    registry: Registry<'_>,
) -> Rendered {
    let version = integer(node, "version");
    let registration = registry
        .nodes
        .iter()
        .find(|entry| entry.kind == kind && Some(entry.version) == version)
        .ok_or_else(|| {
            if registry.nodes.iter().any(|entry| entry.kind == kind) {
                InvalidDocument
            } else {
                UnregisteredNode
            }
        })?;
    if matches!(parent, List { .. } | Row { .. } | TableCell { .. }) {
        return Err(InvalidDocument);
    }
    let children = if node.contains_key("children") {
        let content = match registration.children_display {
            TextDisplay::Inline => Inline,
            TextDisplay::Block => Document,
        };
        render_children(node, content, depth, registry)?
    } else {
        rsx! {}
    };
    (registration.render)(RichTextNodeValue(value), children)
        .map(Ok)
        .map_err(|_| InvalidDocument)
}

fn render_extension(
    node: &Object,
    display: TextDisplay,
    extensions: &[RichTextMarkdownExtension],
) -> Rendered {
    let source = text(node, "source").unwrap_or_default();
    let facts = RichTextMarkdownSource {
        name: text(node, "name").unwrap_or_default(),
        display,
        source,
    };
    let plugin = text(node, "plugin").unwrap_or_default();
    let api_version = integer(node, "apiVersion").unwrap_or_default();
    let mut body = extensions
        .iter()
        .find(|entry| entry.plugin == plugin && entry.api_version == api_version)
        .and_then(|entry| (entry.render)(facts))
        .unwrap_or_else(|| rsx! { "{source}" })
        .map(Ok)
        .map_err(|_| InvalidDocument)?;
    if display == TextDisplay::Block {
        return Ok(body);
    }
    let format = integer(node, "format").unwrap_or_default();
    if format & 1 != 0 {
        body = rsx! { strong { {body} } };
    }
    if format & 2 != 0 {
        body = rsx! { em { {body} } };
    }
    if format & 4 != 0 {
        body = rsx! { del { {body} } };
    }
    Ok(body)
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

fn render_code(
    node: &Object,
    headers: Option<&mut Vec<CodeHeader>>,
    registry: Registry<'_>,
) -> Rendered {
    let language = text(node, "language").filter(|name| !name.is_empty() && *name != "plaintext");
    let label = language.map(|identifier| {
        registry
            .code_languages
            .iter()
            .rev()
            .find(|language| language.identifiers().any(|alias| alias == identifier))
            .map_or(identifier, CodeLanguage::name)
    });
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
                kind if registry.contains(kind) => Err(InvalidDocument),
                _ => Err(UnregisteredNode),
            }
        })
        .collect::<Result<Vec<_>, _>>()?;
    let header_index = headers.map(|headers| {
        let index = headers.len();
        headers.push(CodeHeader {
            language: language.map(str::to_owned),
            label: label.map(str::to_owned),
            source,
        });
        index.to_string()
    });
    Ok(rsx! {
        div { class: "astryx-rich-text__code", "data-richtext-code": header_index,
            "data-language": language,
            if header_index.is_none() {
                if let Some(label) = label {
                    div { class: "astryx-rich-text__language", "{label}" }
                }
            }
            pre { code { "data-language": language,
                for element in elements { {element} }
                if needs_line_end { br {} }
            } }
        }
    })
}

fn render_list(node: &Object, depth: usize, registry: Registry<'_>) -> Rendered {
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
    let body = render_children(node, List { is_check }, depth, registry)?;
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

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;

    use super::render;

    #[test]
    fn stored_copy_payload_excludes_language_and_extra_display_breaks() {
        fn app() -> Element {
            let value = r#"{"root":{"type":"root","children":[
                {"type":"code","language":"rust","children":[
                    {"type":"tab"},{"type":"code-highlight","text":"<&> 👩‍💻"},
                    {"type":"linebreak"},{"type":"text","text":"end\r\n"},{"type":"linebreak"}
                ]},
                {"type":"code","language":"plaintext","children":[]}
            ]}}"#;
            let (content, headers) = render(value, &[], &[], &[]).unwrap();
            assert_eq!(headers[0].source, "\t<&> 👩‍💻\nend\r\n\n");
            assert_eq!(headers[1].source, "");
            content
        }

        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
    }
}
