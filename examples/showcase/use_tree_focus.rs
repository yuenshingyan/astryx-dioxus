use dioxus::prelude::*;

use astryx_dioxus::{TreeFocusItem, UseTreeFocusOptions, use_tree_focus};

/// A role-tree with consumer-owned expansion and leaf activation.
#[component]
pub fn UseTreeFocusExamples() -> Element {
    let mut is_expanded = use_signal(|| false);
    let mut active = use_signal(|| None::<String>);
    let mut opened = use_signal(|| String::from("None"));
    let focus = use_tree_focus(UseTreeFocusOptions {
        has_roving_tab_index: true,
        on_toggle_expand: Some(use_callback(move |id: String| {
            if id == "projects" {
                is_expanded.toggle();
            }
        })),
        on_active_change: Some(use_callback(move |id| active.set(id))),
        on_activate: Some(use_callback(move |(item, _): (TreeFocusItem, _)| {
            let label = item.attribute("data-document-label")?;
            opened.set(label);
            Some(true)
        })),
        ..UseTreeFocusOptions::default()
    });
    let first = focus.clone();
    let last = focus.clone();
    let expanded = is_expanded();
    let active_label = active().unwrap_or_else(|| "None".into());
    rsx! {
        section { "data-use-tree-focus-example": "", aria_labelledby: "use-tree-focus-heading",
            h2 { id: "use-tree-focus-heading", "Hierarchical custom tree" }
            p { "Use the arrow keys to navigate, Right and Left to expand or collapse Projects, and Enter or Space to open a document." }
            button { r#type: "button", onclick: move |_| { first.focus_first(); }, "Focus first item" }
            button { r#type: "button", onclick: move |_| { last.focus_last(); }, "Focus last item" }
            ul { role: "tree", aria_label: "Project documents", onmounted: focus.tree_ref,
                onkeydown: focus.handle_key_down, onfocusin: focus.handle_focus,
                li { role: "treeitem", "data-tree-id": "projects", aria_level: "1", tabindex: -1,
                    aria_expanded: if expanded { "true" } else { "false" },
                    aria_labelledby: "use-tree-focus-projects",
                    span { id: "use-tree-focus-projects", "Projects" }
                    if expanded {
                        ul { role: "group",
                            li { role: "treeitem", "data-tree-id": "brief", "data-document-label": "Design brief",
                                aria_level: "2", tabindex: -1, "Design brief" }
                            li { role: "treeitem", "data-tree-id": "review", aria_level: "2", aria_disabled: "true",
                                tabindex: -1, "Review (unavailable)" }
                        }
                    }
                }
                li { role: "treeitem", "data-tree-id": "notes", "data-document-label": "Café notes",
                    aria_level: "1", tabindex: 0, "Café notes" }
            }
            p { "data-tree-focus-active": "", "Last item focused by navigation: {active_label}" }
            p { "data-tree-focus-opened": "", "Opened document: {opened}" }
        }
    }
}
