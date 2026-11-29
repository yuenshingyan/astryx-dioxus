use std::collections::HashMap;
use std::rc::Rc;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::tree_list_item::{TreeListItem, TreeListRowOptions};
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

/// A named tree with local branch expansion and caller-owned selection.
#[component]
pub fn TreeList(label: String, items: Vec<TreeListItemData>) -> Element {
    render_tree(label, items, None, TreeListVariant::LineGuides, None, None)
}

/// A tree with optional row slots, descriptions, leaf destinations, and a guide variant.
///
/// `row_options` and `row_descriptions` keys are paths of item IDs from the
/// root down to the row (inclusive), so different branches can reuse item IDs.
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
) -> Element {
    let row_options = (!row_options.is_empty()).then(|| Rc::new(row_options));
    let row_descriptions = (!row_descriptions.is_empty()).then(|| Rc::new(row_descriptions));
    render_tree(label, items, row_options, variant, row_descriptions, header)
}

fn render_tree(
    label: String,
    items: Vec<TreeListItemData>,
    row_options: Option<Rc<HashMap<Vec<String>, TreeListRowOptions>>>,
    variant: TreeListVariant,
    row_descriptions: Option<Rc<HashMap<Vec<String>, String>>>,
    header: Option<Element>,
) -> Element {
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
            onmounted: move |_| {
                if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                let eval = document::eval(concat!(
                        include_str!("../utils/typeahead_match.js"),
                        include_str!("../hooks/use_tree_focus.js"),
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
                    row_options: row_options.clone(),
                    row_descriptions: row_descriptions.clone(),
                    ancestor_ids: Vec::new(),
                    variant,
                }
            }
        }
    }
}
