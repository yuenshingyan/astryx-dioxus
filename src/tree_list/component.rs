use std::collections::HashMap;
use std::rc::Rc;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::tree_list_item::{TreeListItem, TreeListRowOptions, TreeListRowStyle};
use crate::utils::is_renderable::is_renderable;

/// A recursive entry with a stable ID among its siblings.
#[derive(Clone, PartialEq)]
pub struct TreeListItemData {
    pub id: String,
    pub label: String,
    pub children: Vec<Self>,
    /// The branch's expansion state until the user toggles it locally.
    pub is_expanded: bool,
    pub is_disabled: bool,
    pub is_selected: bool,
    pub onclick: Option<EventHandler<MouseEvent>>,
}

impl TreeListItemData {
    /// Creates an enabled, unselected leaf.
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            children: Vec::new(),
            is_expanded: false,
            is_disabled: false,
            is_selected: false,
            onclick: None,
        }
    }
}

/// Visual treatment of branch connectors, independent of indentation.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TreeListVariant {
    /// Show vertical guides between levels.
    #[default]
    LineGuides,
    /// Indent levels without drawing guide lines.
    NoGuides,
}

/// Vertical spacing of rows, independent of the guide variant.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TreeListDensity {
    /// Reduced block padding.
    Compact,
    /// Standard block padding.
    #[default]
    Balanced,
    /// Increased block padding.
    Spacious,
}

impl TreeListDensity {
    fn as_str(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Balanced => "balanced",
            Self::Spacious => "spacious",
        }
    }
}

/// A named tree with local branch expansion and caller-owned selection.
#[component]
pub fn TreeList(label: String, items: Vec<TreeListItemData>) -> Element {
    render_tree(
        label,
        items,
        None,
        TreeListVariant::LineGuides,
        TreeListDensity::Balanced,
        None,
    )
}

/// A tree with optional row slots, descriptions, leaf destinations, and a guide variant.
///
/// `row_options`, `row_descriptions`, and `row_styles` keys are paths of item
/// IDs from the root down to the row (inclusive), so branches can reuse IDs.
/// A renderable `header` precedes and names the tree instead of `label`.
/// Wrap the component in a layout container if the header and tree need to
/// occupy a single grid or flex item.
#[component]
pub fn TreeListWithOptions(
    label: String,
    items: Vec<TreeListItemData>,
    #[props(default)] row_options: HashMap<Vec<String>, TreeListRowOptions>,
    #[props(default)] variant: TreeListVariant,
    #[props(default)] row_descriptions: HashMap<Vec<String>, String>,
    #[props(optional)] header: Option<Element>,
    #[props(default)] density: TreeListDensity,
    #[props(default)] row_styles: HashMap<Vec<String>, TreeListRowStyle>,
) -> Element {
    let has_custom_rows =
        !row_options.is_empty() || !row_descriptions.is_empty() || !row_styles.is_empty();
    let rows = has_custom_rows.then(|| {
        Rc::new(TreeListRows {
            options: row_options,
            descriptions: row_descriptions,
            styles: row_styles,
        })
    });
    render_tree(label, items, rows, variant, density, header)
}

#[derive(PartialEq)]
pub(super) struct TreeListRows {
    pub(super) options: HashMap<Vec<String>, TreeListRowOptions>,
    pub(super) descriptions: HashMap<Vec<String>, String>,
    pub(super) styles: HashMap<Vec<String>, TreeListRowStyle>,
}

fn render_tree(
    label: String,
    items: Vec<TreeListItemData>,
    rows: Option<Rc<TreeListRows>>,
    variant: TreeListVariant,
    density: TreeListDensity,
    header: Option<Element>,
) -> Element {
    // An expandable descendant necessarily has an expandable root ancestor.
    let has_expandable_items = items.iter().any(|item| !item.children.is_empty());
    let id = use_hook(|| format!("astryx-tree-list-{}", current_scope_id().0));
    let mount_id = id.clone();
    let header = header.filter(is_renderable);
    let header_id = header.as_ref().map(|_| format!("{id}-header"));
    let tree_label = header_id.is_none().then_some(label);
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    rsx! {
        // Keep the tree mounted when the optional naming content changes.
        if let Some(header) = header {
            div { id: header_id.clone(), class: "astryx-tree-list__header", {header} }
        }
        div { id, class: "astryx-tree-list", role: "tree",
            "aria-label": tree_label, "aria-labelledby": header_id,
            "data-density": density.as_str(),
            onmounted: move |_| {
                if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                let eval = document::eval(concat!(
                        include_str!("../utils/typeahead_match.js"),
                        include_str!("../hooks/use_tree_focus.js"),
                        include_str!("../motion/theme_timing.js"),
                        include_str!("../utils/touch_queries.js"),
                        include_str!("tree_list_touch.js"),
                        include_str!("tree_list.js"),
                    ));
                let _ = eval.send(mount_id.clone());
                controller.set(Some(eval));
            },
            for (index, item) in items.into_iter().enumerate() {
                TreeListItem {
                    key: "{item.id}",
                    item,
                    is_initial_stop: index == 0,
                    rows: rows.clone(),
                    has_expandable_items,
                    ancestor_ids: Vec::new(),
                    variant,
                }
            }
        }
    }
}
