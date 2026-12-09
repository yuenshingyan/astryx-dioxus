use std::collections::HashSet;
use std::fmt::Write as _;
use std::rc::Rc;

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::JsCast;
#[cfg(target_arch = "wasm32")]
use web_sys::{Element as DomElement, MouseEvent as DomMouseEvent};

#[cfg(target_arch = "wasm32")]
use crate::hooks::use_clickable_container::native::{has_interactive_ancestor, has_text_selection};
use crate::i18n::use_message;
use crate::table::{TableDataRow, TableRow};
use crate::{Icon, IconSize};

/// Structural information for one item in the caller's visible, depth-first rows.
#[derive(Clone, PartialEq, Eq)]
pub struct TableTreeRowMeta {
    /// Unique, stable tree item identifier.
    pub id: String,
    /// Depth; roots are at level zero.
    pub level: usize,
    /// Whether the row has a disclosure button, even if children aren't loaded yet.
    pub has_children: bool,
    /// Current expansion state, supplied by the caller.
    pub is_expanded: bool,
}

/// Logical inline indentation per level in a tree cell.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TableTreeIndent {
    /// The spacing-3 token.
    Sm,
    /// The spacing-4 token (default).
    #[default]
    Md,
    /// The spacing-6 token.
    Lg,
}

impl TableTreeIndent {
    fn token(self) -> &'static str {
        match self {
            Self::Sm => "--spacing-3",
            Self::Md => "--spacing-4",
            Self::Lg => "--spacing-6",
        }
    }
}

/// Aggregate expansion across expandable rows, including unmounted branches.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TableTreeExpansion {
    /// No expandable row is expanded.
    None,
    /// Some, but not all, expandable rows are expanded.
    Indeterminate,
    /// Every expandable row is expanded.
    All,
}

/// Inputs for the optional expand-all disclosure in the tree column header.
#[derive(Clone, Copy, PartialEq)]
pub struct TableTreeExpandAllControl {
    /// The current aggregate state. Mixed state offers Expand all, like None.
    pub is_all_expanded: TableTreeExpansion,
    /// Requests expansion of every expandable row.
    pub on_expand_all: EventHandler<()>,
    /// Requests collapse of every expandable row.
    pub on_collapse_all: EventHandler<()>,
}

type RowMeta = Box<dyn Fn(&TableDataRow) -> Option<TableTreeRowMeta>>;
type RowLabel = Box<dyn Fn(&TableDataRow) -> String>;

/// Tree plugin configuration. The caller owns expansion and the visible row list.
pub struct UseTableTreeDataConfig {
    get_row_meta: RowMeta,
    on_toggle_item: EventHandler<TableDataRow>,
    get_row_label: Option<RowLabel>,
    /// When false, the plugin does not query row metadata or make any changes to the Table.
    pub has_expandable_rows: bool,
    /// Indent step per level.
    pub indent: TableTreeIndent,
    /// Ordered keys corresponding to existing data cells, including any leading `__` utility cells.
    /// Unspecified keys are their decimal cell indices (for example, `"0"`).
    pub column_keys: Vec<String>,
    /// Defaults to the first non-utility column. A missing key falls back the same way.
    pub tree_column_key: Option<String>,
    /// `None` hides the control (default); `Some` enables it with all required inputs.
    /// Set `data-column-key` on the corresponding `TableHeaderCell` to match its column key.
    pub expand_all_control: Option<TableTreeExpandAllControl>,
    /// Allow pointer clicks in non-interactive row content to toggle expansion. Defaults to false.
    pub has_row_click_expansion: bool,
}

impl UseTableTreeDataConfig {
    /// Set the required tree inputs, with optional features disabled by default.
    /// `get_row_meta` may return `None` to leave an item undecorated.
    /// `on_toggle_item` requests a toggle; Table never mutates the caller's state.
    pub fn new(
        get_row_meta: impl Fn(&TableDataRow) -> Option<TableTreeRowMeta> + 'static,
        on_toggle_item: EventHandler<TableDataRow>,
        has_expandable_rows: bool,
    ) -> Self {
        Self {
            get_row_meta: Box::new(get_row_meta),
            on_toggle_item,
            has_expandable_rows,
            get_row_label: None,
            indent: TableTreeIndent::default(),
            column_keys: Vec::new(),
            tree_column_key: None,
            expand_all_control: None,
            has_row_click_expansion: false,
        }
    }

    /// Provide a human-readable identity for localized disclosure names.
    /// Without this callback, or when it returns blank text, use the generic name.
    pub fn with_row_label(
        mut self,
        get_row_label: impl Fn(&TableDataRow) -> String + 'static,
    ) -> Self {
        self.get_row_label = Some(Box::new(get_row_label));
        self
    }
}

/// Decoration for visible Table rows; pass as the `tree` prop in data mode.
#[derive(Clone)]
pub struct TableTreeData(Rc<UseTableTreeDataConfig>);

impl PartialEq for TableTreeData {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// Builds a tree disclosure plugin from caller-owned state or a preflattened server view.
pub fn use_table_tree_data(config: UseTableTreeDataConfig) -> TableTreeData {
    TableTreeData(Rc::new(config))
}

impl TableTreeData {
    pub(in crate::table) fn is_active(&self) -> bool {
        self.0.has_expandable_rows
    }

    fn column(&self, cell_count: usize) -> (usize, String) {
        let config = &self.0;
        let key_at = |index: usize| {
            config
                .column_keys
                .get(index)
                .filter(|key| !key.trim().is_empty())
                .cloned()
                .unwrap_or_else(|| index.to_string())
        };
        let index = config
            .tree_column_key
            .as_ref()
            .and_then(|key| (0..cell_count).find(|&i| key_at(i) == *key))
            .or_else(|| (0..cell_count).find(|&i| !key_at(i).starts_with("__")))
            .unwrap_or_default();
        (index, key_at(index))
    }

    pub(in crate::table) fn prepare<'a>(
        &'a self,
        rows: &[TableDataRow],
        prefix: &str,
    ) -> PreparedTree<'a> {
        let config = &self.0;
        let cell_count = rows
            .iter()
            .map(|row| row.cells.len())
            .max()
            .unwrap_or_default();
        let (column_index, column_key) = self.column(cell_count.max(config.column_keys.len()));
        let mut ids = HashSet::with_capacity(rows.len());
        let mut rows: Vec<Option<PreparedRow>> = rows
            .iter()
            .map(|row| {
                let meta = (config.get_row_meta)(row)?;
                if meta.id.trim().is_empty() || !ids.insert(meta.id.clone()) {
                    return None;
                }
                let id = row_dom_id(prefix, &meta.id);
                Some(PreparedRow {
                    meta,
                    id,
                    controls: Vec::new(),
                })
            })
            .collect();

        // Depth-first input makes direct child references deterministic without DOM
        // queries, including on the first server render and after server appends.
        let mut ancestors: Vec<(usize, usize)> = Vec::new();
        for index in 0..rows.len() {
            let Some(row) = &rows[index] else {
                ancestors.clear();
                continue;
            };
            let level = row.meta.level;
            while ancestors.last().is_some_and(|&(depth, _)| depth >= level) {
                ancestors.pop();
            }
            if let Some(&(depth, parent_index)) = ancestors.last()
                && level - depth == 1
            {
                let child_id = row.id.clone();
                if let Some(parent) = &mut rows[parent_index]
                    && parent.meta.has_children
                    && parent.meta.is_expanded
                {
                    parent.controls.push(child_id);
                }
            }
            ancestors.push((level, index));
        }
        PreparedTree {
            config,
            column_index,
            column_key,
            rows,
        }
    }
}

fn row_dom_id(prefix: &str, id: &str) -> String {
    let mut encoded = format!("{prefix}-tree-");
    for c in id.chars() {
        if c.is_ascii_alphanumeric() || c == '-' {
            encoded.push(c);
        } else {
            let _ = write!(encoded, "_{:x}_", u32::from(c));
        }
    }
    encoded
}

#[derive(Clone, PartialEq)]
struct TreeHeaderContext(Signal<Option<(String, TableTreeExpandAllControl)>>);

pub(in crate::table) fn provide_tree_header(tree: Option<&PreparedTree<'_>>) {
    let settings = tree.and_then(|tree| {
        let control = tree.config.expand_all_control?;
        Some((tree.column_key.clone(), control))
    });
    let mut context = use_context_provider(|| TreeHeaderContext(Signal::new(settings.clone())));
    if *context.0.peek() != settings {
        context.0.set(settings);
    }
}

pub(in crate::table) fn render_tree_header(column_key: &str, content: Element) -> Element {
    let control = try_consume_context::<TreeHeaderContext>().and_then(|context| {
        let state = context.0.read();
        let (key, control) = state.as_ref()?;
        (key == column_key).then_some(*control)
    });
    let Some(control) = control else {
        return content;
    };
    let is_expanded = control.is_all_expanded == TableTreeExpansion::All;
    let (label, on_toggle) = if is_expanded {
        (
            use_message("@astryx.tableTree.collapseAllRows", "Collapse all rows"),
            control.on_collapse_all,
        )
    } else {
        (
            use_message("@astryx.tableTree.expandAllRows", "Expand all rows"),
            control.on_expand_all,
        )
    };
    rsx! {
        span { class: "astryx-table-tree__header",
            TreeDisclosure { label, is_expanded, controls: None, on_toggle: move |_| on_toggle.call(()) }
            {content}
        }
    }
}

struct PreparedRow {
    meta: TableTreeRowMeta,
    id: String,
    controls: Vec<String>,
}

pub(in crate::table) struct PreparedTree<'a> {
    config: &'a UseTableTreeDataConfig,
    column_index: usize,
    column_key: String,
    rows: Vec<Option<PreparedRow>>,
}

impl PreparedTree<'_> {
    pub(in crate::table) fn decorate(
        &mut self,
        index: usize,
        row: &mut TableDataRow,
    ) -> Option<TreeRowProps> {
        let prepared = self.rows.get_mut(index)?.take()?;
        let has_children = prepared.meta.has_children;
        let is_expanded = prepared.meta.is_expanded;
        let identity = if has_children {
            self.config.get_row_label.as_ref().map(|get| get(row))
        } else {
            None
        };
        let action = has_children.then(|| RowAction {
            item: Rc::new(row.clone()),
            on_toggle_item: self.config.on_toggle_item,
        });
        let on_row_click = if self.config.has_row_click_expansion {
            action.clone()
        } else {
            None
        };
        if let Some(cell) = row.cells.get_mut(self.column_index) {
            let level = prepared.meta.level;
            let token = self.config.indent.token();
            let style =
                (level > 0).then(|| format!("padding-inline-start:calc({level} * var({token}))"));
            let controls = (!prepared.controls.is_empty()).then(|| prepared.controls.join(" "));
            let content = std::mem::replace(cell, VNode::empty());
            *cell = rsx! {
                div { class: "astryx-table-tree__cell", style,
                    if let Some(action) = action {
                        RowDisclosure { identity, is_expanded, controls, action }
                    } else {
                        span { class: "astryx-table-tree__spacer", "aria-hidden": "true" }
                    }
                    {content}
                }
            };
        }
        Some(TreeRowProps {
            id: prepared.id,
            on_row_click,
        })
    }
}

#[derive(Clone, PartialEq)]
struct RowAction {
    item: Rc<TableDataRow>,
    on_toggle_item: EventHandler<TableDataRow>,
}

impl RowAction {
    fn toggle(&self) {
        self.on_toggle_item.call((*self.item).clone());
    }
}

#[derive(Clone, PartialEq)]
pub(in crate::table) struct TreeRowProps {
    id: String,
    on_row_click: Option<RowAction>,
}

impl TreeRowProps {
    pub(in crate::table) fn render(
        self,
        key: String,
        cells: Element,
        mut attributes: Vec<Attribute>,
    ) -> Element {
        let Self { id, on_row_click } = self;
        if let Some(on_row_click) = on_row_click {
            let row_id = id.clone();
            attributes.push(onclick(move |event: MouseEvent| {
                if allows_row_click(&event, &row_id) {
                    on_row_click.toggle();
                }
            }));
            rsx! {
                TableRow { key: "{key}", id, class: "astryx-table-tree__clickable-row",
                    attributes, {cells}
                }
            }
        } else {
            rsx! { TableRow { key: "{key}", id, attributes, {cells} } }
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn allows_row_click(event: &MouseEvent, row_id: &str) -> bool {
    let data = event.data();
    let Some(native) = data.downcast::<DomMouseEvent>() else {
        return false;
    };
    if native.detail() <= 0 || native.button() != 0 || native.default_prevented() {
        return false;
    }
    let Some(target) = native
        .target()
        .and_then(|target| target.dyn_into::<DomElement>().ok())
    else {
        return false;
    };
    target.closest("tr").ok().flatten().is_some_and(|row| {
        row.id() == row_id
            && !has_interactive_ancestor(&target, &row)
            && target
                .closest("label,summary,[contenteditable]:not([contenteditable='false'])")
                .ok()
                .flatten()
                .is_none()
            && !has_text_selection(&row)
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn allows_row_click(_: &MouseEvent, _: &str) -> bool {
    false
}

#[component]
fn RowDisclosure(
    #[props(!optional)] identity: Option<String>,
    is_expanded: bool,
    #[props(!optional)] controls: Option<String>,
    action: RowAction,
) -> Element {
    let label = match (
        is_expanded,
        identity.as_deref().map(str::trim).filter(|s| !s.is_empty()),
    ) {
        (false, Some(name)) => use_message("@astryx.tableTree.expandRowNamed", "Expand {label}")
            .replace("{label}", name),
        (true, Some(name)) => use_message("@astryx.tableTree.collapseRowNamed", "Collapse {label}")
            .replace("{label}", name),
        (false, None) => use_message("@astryx.tableTree.expandRow", "Expand row"),
        (true, None) => use_message("@astryx.tableTree.collapseRow", "Collapse row"),
    };
    rsx! { TreeDisclosure { label, is_expanded, controls, on_toggle: move |_| action.toggle() } }
}

#[component]
fn TreeDisclosure(
    label: String,
    is_expanded: bool,
    #[props(!optional)] controls: Option<String>,
    on_toggle: EventHandler<MouseEvent>,
) -> Element {
    rsx! {
        button {
            r#type: "button", class: "astryx-table-tree__disclosure",
            "aria-label": label, "aria-expanded": if is_expanded { "true" } else { "false" },
            "aria-controls": controls,
            onclick: move |event| {
                event.stop_propagation();
                on_toggle.call(event);
            },
            Icon { icon: "chevronRight", size: IconSize::ExtraSmall, class: "astryx-table-tree__chevron" }
        }
    }
}
