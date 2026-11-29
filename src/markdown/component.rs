// Adapted from Astryx Markdown/Markdown.tsx. See THIRD_PARTY_NOTICES.md.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use dioxus::prelude::*;

use crate::i18n::use_message;
use crate::link::render_navigation_anchor_with_click;
use crate::{
    Blockquote, CheckboxIndicatorState, CheckboxInput, CheckboxList, CheckboxListItem, Citation,
    CitationSource, CitationVariant, Code, CodeBlockProps, CodeBlockWithLanguage, Heading,
    HeadingLevel, ItemLabel, LinkComponentType, List, ListDensity, ListItem, ListMarkerStyle,
    SizeValue, Table, TableBody, TableCell, TableCellScope, TableDividers, TableHeader,
    TableHeaderCell, TableRow, TableTextOverflow, TextDisplay, use_link_component,
};

use super::autolink::MarkdownAutolink;
use super::parser::{
    Block, CellAlignment, Inline, Item, ParseOptions, Table as ParsedTable, parse_blocks,
    parse_inline, plain_text,
};
use super::renderers::{
    MarkdownCitationRenderProps, MarkdownCodeRenderProps, MarkdownComponents,
    MarkdownHeadingRenderProps, MarkdownImageRenderProps, MarkdownLinkRenderProps,
    MarkdownMathRenderProps,
};
use super::url::markdown_url;

const TABLE_COLUMN_MIN_CH: usize = 4;
const TABLE_COLUMN_MAX_CH: usize = 24;
const TABLE_COLUMN_TARGET_LINES: usize = 2;
const TABLE_HEADER_ONE_LINE_MAX_CH: usize = 20;

/// Vertical spacing between Markdown blocks.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkdownDensity {
    /// Standard document spacing.
    #[default]
    Default,
    /// Reduced space for narrow or embedded surfaces.
    Compact,
}

/// Position of the width-limited prose column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MarkdownContentAlign {
    /// Start at the logical inline edge.
    #[default]
    Start,
    /// Center the column without centering its text.
    Center,
}

/// Renders a Markdown source string as Dioxus nodes. HTML in source is inert.
///
/// Block display renders a document; inline display parses phrasing only. See
/// `docs/markdown-port.md` for the supported grammar and pending upstream features.
#[component]
pub fn Markdown(
    /// The Markdown string. Dioxus reserves children for rendered elements.
    source: String,
    #[props(default = TextDisplay::Block)] display: TextDisplay,
    #[props(default)] density: MarkdownDensity,
    #[props(default = HeadingLevel::One)] heading_level_start: HeadingLevel,
    #[props(default = SizeValue::Pixels(680.0))] content_width: SizeValue,
    #[props(default)] content_align: MarkdownContentAlign,
    /// Opt into literal URL and email recognition in prose.
    #[props(default)]
    autolink: Option<MarkdownAutolink>,
    /// Resolvable citation IDs and their corresponding source metadata.
    #[props(default)]
    sources: HashMap<String, CitationSource>,
    /// Label chips by default, or superscript citation numbers.
    #[props(default)]
    citation_style: CitationVariant,
    /// Optional renderers for individual Markdown parts.
    #[props(default)]
    components: MarkdownComponents,
    /// Return `false` to cancel navigation. Rejected destinations never reach this callback.
    #[props(default)]
    on_link_click: Option<Callback<(String, MouseEvent), bool>>,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let citation_ids = sources.keys().map(String::as_str).collect::<HashSet<_>>();
    let options = ParseOptions {
        autolink,
        citation_ids: &citation_ids,
        has_math: components.math.is_some(),
    };
    let renderer = RenderMarkdown {
        sources: &sources,
        citation_style,
        citation_numbers: RefCell::default(),
        components: &components,
        heading_level_start,
        link: use_link_component(None),
        on_link_click,
        task_list_label: use_message("@astryx.markdown.taskList", "Task list"),
    };
    let density = match density {
        MarkdownDensity::Default => "default",
        MarkdownDensity::Compact => "compact",
    };
    let class = format!("astryx-markdown {class}");
    let attributes = attributes
        .into_iter()
        .filter(|attribute| {
            attribute.name != "dangerous_inner_html"
                && !(display == TextDisplay::Block && attribute.name == "role")
        })
        .collect::<Vec<_>>();
    let source = source.replace("\r\n", "\n").replace('\r', "\n");
    if display == TextDisplay::Inline {
        return rsx! {
            span { class: "{class} astryx-markdown--inline", style, "data-density": density,
                ..attributes, {renderer.inlines(&parse_inline(&source, options))}
            }
        };
    }
    let width = content_width.as_css()?;
    let content_style = format!("--_markdown-width:{width};{style}");
    let align = match content_align {
        MarkdownContentAlign::Start => "start",
        MarkdownContentAlign::Center => "center",
    };
    rsx! {
        div { class, style: content_style, role: "document", "data-density": density, "data-content-align": align,
            ..attributes, {renderer.blocks(&parse_blocks(&source, options), 0)}
        }
    }
}

struct RenderMarkdown<'a> {
    sources: &'a HashMap<String, CitationSource>,
    citation_style: CitationVariant,
    citation_numbers: RefCell<HashMap<String, u32>>,
    components: &'a MarkdownComponents,
    heading_level_start: HeadingLevel,
    link: Option<LinkComponentType>,
    on_link_click: Option<Callback<(String, MouseEvent), bool>>,
    task_list_label: String,
}

impl RenderMarkdown<'_> {
    fn inlines(&self, nodes: &[Inline]) -> Element {
        rsx! { for node in nodes { {self.inline(node)} } }
    }

    fn inline(&self, node: &Inline) -> Element {
        match node {
            Inline::Text(value) | Inline::Literal(value) | Inline::Delimiter(value) => {
                rsx! { "{value}" }
            }
            Inline::Code(value) => {
                if let Some(render) = self.components.inline_code {
                    return render.call(value.clone());
                }
                rsx! { Code { "{value}" } }
            }
            Inline::Math(value) => self.math(value, TextDisplay::Inline),
            Inline::Citation { id, marker } => self.citation(id, marker),
            Inline::Emphasis(children) => rsx! { em { {self.inlines(children)} } },
            Inline::Strong(children) => {
                rsx! { strong { class: "astryx-markdown__strong", {self.inlines(children)} } }
            }
            Inline::Delete(children) => {
                rsx! { del { class: "astryx-markdown__delete", {self.inlines(children)} } }
            }
            Inline::Link(url, children) => self.link(url, self.inlines(children)),
            Inline::Image { src, alt } if src.is_empty() => rsx! { span { "[{alt}]" } },
            Inline::Image { src, alt } => {
                if let Some(render) = self.components.image {
                    return render.call(MarkdownImageRenderProps {
                        src: src.clone(),
                        alt: alt.clone(),
                    });
                }
                rsx! { img { class: "astryx-markdown__image", src: src.clone(), alt: alt.clone() } }
            }
            Inline::Break => rsx! { br {} },
        }
    }

    fn math(&self, value: &str, display: TextDisplay) -> Element {
        let Some(render) = self.components.math else {
            return rsx! {};
        };
        render.call(MarkdownMathRenderProps {
            value: value.to_owned(),
            display,
        })
    }

    fn citation(&self, id: &str, marker: &str) -> Element {
        let Some(mut source) = self.sources.get(id).cloned() else {
            return rsx! { "{marker}" };
        };
        source.url = source.url.as_deref().and_then(markdown_url);
        source.src = source.src.as_deref().and_then(markdown_url);
        let number = {
            let mut numbers = self.citation_numbers.borrow_mut();
            let next = u32::try_from(numbers.len())
                .unwrap_or(u32::MAX)
                .saturating_add(1);
            *numbers.entry(id.to_owned()).or_insert(next)
        };
        let variant = self.citation_style;
        if let Some(render) = self.components.citation {
            return render.call(MarkdownCitationRenderProps {
                source,
                number,
                variant,
            });
        }
        rsx! { Citation { source, number, variant } }
    }

    fn link(&self, url: &str, children: Element) -> Element {
        if let Some(render) = self.components.link {
            return render.call(MarkdownLinkRenderProps {
                href: url.to_owned(),
                children,
            });
        }
        if url.is_empty() {
            return rsx! { span { {children} } };
        }
        let class = "astryx-markdown__link";
        let onclick = self.on_link_click.map(|handler| {
            let href = url.to_owned();
            EventHandler::new(move |event: MouseEvent| {
                if !handler.call((href.clone(), event.clone())) {
                    event.prevent_default();
                }
            })
        });
        if url.starts_with("https://") || url.starts_with("http://") {
            rsx! {
                a { class, href: url.to_owned(), target: "_blank", rel: "noopener noreferrer",
                    onclick: move |event| { if let Some(handler) = onclick { handler.call(event); } },
                    {children}
                }
            }
        } else {
            render_navigation_anchor_with_click(
                url.to_owned(),
                self.link,
                vec![Attribute::new("class", class, None, false)],
                children,
                None,
                onclick,
            )
        }
    }

    fn blocks(&self, nodes: &[Block], list_depth: usize) -> Element {
        rsx! { for node in nodes { {self.block(node, list_depth)} } }
    }

    fn block(&self, node: &Block, list_depth: usize) -> Element {
        match node {
            Block::Heading(depth, nodes) => {
                let level =
                    HeadingLevel::try_from((depth + self.heading_level_start.number() - 1).min(6))?;
                if let Some(render) = self.components.heading {
                    return render.call(MarkdownHeadingRenderProps {
                        level,
                        children: self.inlines(nodes),
                    });
                }
                let class = if *depth <= 3 {
                    "astryx-markdown__heading--major"
                } else {
                    "astryx-markdown__heading--minor"
                };
                rsx! { Heading { level, dir: "auto", class: "astryx-markdown__block astryx-markdown__prose {class}", {self.inlines(nodes)} } }
            }
            Block::Paragraph(nodes) if matches!(nodes.as_slice(), [Inline::Image { .. }]) => rsx! {
                div { class: "astryx-markdown__block astryx-markdown__prose astryx-markdown__image-block", {self.inlines(nodes)} }
            },
            Block::Paragraph(nodes) => {
                if let Some(render) = self.components.paragraph {
                    return render.call(self.inlines(nodes));
                }
                rsx! {
                    div { class: "astryx-markdown__block astryx-markdown__prose", role: "paragraph", dir: "auto", {self.inlines(nodes)} }
                }
            }
            Block::Quote(nodes) => {
                if let Some(render) = self.components.blockquote {
                    return render.call(self.blocks(nodes, list_depth));
                }
                rsx! {
                    Blockquote { class: "astryx-markdown__block astryx-markdown__prose astryx-markdown__quote", dir: "auto", {self.blocks(nodes, list_depth)} }
                }
            }
            Block::List { start, items } => self.list(*start, items, list_depth),
            Block::Table(table) => self.table(table),
            Block::Fence {
                code,
                language,
                is_diff,
                identifier,
            } => {
                if let Some(render) = self.components.code {
                    return render.call(MarkdownCodeRenderProps {
                        code: code.clone(),
                        language: identifier.clone(),
                    });
                }
                let props = CodeBlockProps::builder()
                    .code(code.clone())
                    .is_diff(*is_diff)
                    .is_wrapped(true)
                    .is_collapsible(true)
                    .has_copy_button(true)
                    .build();
                rsx! {
                    div { class: "astryx-markdown__block astryx-markdown__fence",
                        CodeBlockWithLanguage { language: language.clone(), block: props }
                    }
                }
            }
            Block::Math(value) => self.math(value, TextDisplay::Block),
            Block::Rule => {
                if let Some(render) = self.components.hr {
                    return render.call(());
                }
                rsx! { hr { class: "astryx-markdown__block astryx-markdown__rule" } }
            }
        }
    }

    fn table(&self, table: &ParsedTable) -> Element {
        let columns = table.header.iter().zip(&table.alignments).enumerate().map(
            |(column, (header, &alignment))| {
                let header_len = plain_text(header).encode_utf16().count();
                let max_len = table
                    .rows
                    .iter()
                    .filter_map(|row| row.get(column))
                    .map(|cell| plain_text(cell).encode_utf16().count())
                    .fold(header_len, usize::max);
                let width = max_len
                    .div_ceil(TABLE_COLUMN_TARGET_LINES)
                    .max(header_len.min(TABLE_HEADER_ONE_LINE_MAX_CH))
                    .clamp(TABLE_COLUMN_MIN_CH, TABLE_COLUMN_MAX_CH);
                (header, alignment, width)
            },
        );
        rsx! {
            div { class: "astryx-markdown__block astryx-markdown__table",
                Table { class: "astryx-markdown__table-grid", dividers: TableDividers::Grid, text_overflow: TableTextOverflow::Wrap,
                    TableHeader {
                        TableRow {
                            for (cell, alignment, width) in columns {
                                TableHeaderCell {
                                    class: "astryx-markdown__table-cell", scope: TableCellScope::Column, dir: "auto",
                                    style: format!("min-inline-size:{width}ch"),
                                    "data-cell-align": explicit_alignment(alignment),
                                    {self.inlines(cell)}
                                }
                            }
                        }
                    }
                    if !table.rows.is_empty() {
                        TableBody {
                            for row in &table.rows {
                                TableRow {
                                    for (index, &alignment) in table.alignments.iter().enumerate() {
                                        TableCell { class: "astryx-markdown__table-cell", dir: "auto", "data-cell-align": explicit_alignment(alignment),
                                            if let Some(cell) = row.get(index) {
                                                {self.inlines(cell)}
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn list(&self, start: Option<i32>, items: &[Item], depth: usize) -> Element {
        let class = "astryx-markdown__block astryx-markdown__prose astryx-markdown__list";
        let is_simple = items
            .iter()
            .all(|item| matches!(item.blocks.as_slice(), [Block::Paragraph(_)]));
        let is_task_list = is_simple && items.iter().all(|item| item.checked.is_some());
        if is_task_list {
            return rsx! {
                div { class,
                    CheckboxList { label: self.task_list_label.clone(), is_label_hidden: true, density: ListDensity::Compact,
                        for item in items { {self.simple_item(item)} }
                    }
                }
            };
        }
        let list_style = if start.is_some() {
            ListMarkerStyle::Decimal
        } else if depth.is_multiple_of(2) {
            ListMarkerStyle::Disc
        } else {
            ListMarkerStyle::Circle
        };
        rsx! {
            div { class,
                if is_simple {
                    List { list_style, start, density: ListDensity::Compact,
                        for item in items { {self.simple_item(item)} }
                    }
                } else {
                    // ListItem's rich label is a phrasing slot, not a flow container.
                    List { list_style, start, class: "astryx-markdown__flow-list", density: ListDensity::Compact,
                        for item in items { {self.flow_item(item, depth)} }
                    }
                }
            }
        }
    }

    fn simple_item(&self, item: &Item) -> Element {
        let [Block::Paragraph(nodes)] = item.blocks.as_slice() else {
            return rsx! {};
        };
        let content = self.inlines(nodes);
        if let Some(checked) = item.checked {
            let label = plain_text(nodes);
            let accessible_label = (!label.trim().is_empty()).then_some(label);
            let is_checked = checked_state(checked);
            rsx! {
                CheckboxListItem { class: "astryx-markdown__task", label: ItemLabel::Rich(content), accessible_label,
                    is_checked, is_read_only: true, dir: "auto" }
            }
        } else {
            rsx! { ListItem { label: ItemLabel::Rich(content), dir: "auto" } }
        }
    }

    fn flow_item(&self, item: &Item, depth: usize) -> Element {
        let content = self.blocks(&item.blocks, depth + 1);
        if let Some(checked) = item.checked {
            let label = item
                .blocks
                .iter()
                .find_map(|block| match block {
                    Block::Paragraph(nodes) => Some(plain_text(nodes)),
                    _ => None,
                })
                .filter(|label| !label.trim().is_empty())
                .unwrap_or_else(|| self.task_list_label.clone());
            rsx! {
                li { class: "astryx-markdown__flow-task", dir: "auto",
                    CheckboxInput { label, value: checked_state(checked), is_label_hidden: true, is_read_only: true }
                    div { {content} }
                }
            }
        } else {
            rsx! { li { dir: "auto", {content} } }
        }
    }
}

fn explicit_alignment(alignment: CellAlignment) -> Option<&'static str> {
    match alignment {
        CellAlignment::Default => None,
        CellAlignment::Start => Some("start"),
        CellAlignment::Center => Some("center"),
        CellAlignment::End => Some("end"),
    }
}

fn checked_state(checked: bool) -> CheckboxIndicatorState {
    if checked {
        CheckboxIndicatorState::Checked
    } else {
        CheckboxIndicatorState::Unchecked
    }
}
