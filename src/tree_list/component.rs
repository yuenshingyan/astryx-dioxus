use std::collections::HashMap;
use std::rc::Rc;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::tree_list_item::{TreeListItem, TreeListRowOptions};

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
    render_tree(label, items, None, TreeListVariant::LineGuides)
}

/// A tree with optional row slots, leaf destinations, and a guide variant.
///
/// `row_options` keys are paths of item IDs from the root down to the row
/// (inclusive), so siblings in different branches can reuse the same IDs.
#[component]
pub fn TreeListWithOptions(
    label: String,
    items: Vec<TreeListItemData>,
    #[props(default)] row_options: HashMap<Vec<String>, TreeListRowOptions>,
    #[props(default)] variant: TreeListVariant,
) -> Element {
    let row_options = (!row_options.is_empty()).then(|| Rc::new(row_options));
    render_tree(label, items, row_options, variant)
}

fn render_tree(
    label: String,
    items: Vec<TreeListItemData>,
    row_options: Option<Rc<HashMap<Vec<String>, TreeListRowOptions>>>,
    variant: TreeListVariant,
) -> Element {
    let id = use_hook(|| format!("astryx-tree-list-{}", current_scope_id().0));
    let mount_id = id.clone();
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    rsx! {
        div { id, class: "astryx-tree-list", role: "tree", "aria-label": label,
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
                    ancestor_ids: Vec::new(),
                    variant,
                }
            }
        }
    }
}
