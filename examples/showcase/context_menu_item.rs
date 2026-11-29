use dioxus::prelude::*;

use astryx_dioxus::{ContextMenu, ContextMenuItem};

#[component]
pub(super) fn ContextMenuItemExamples() -> Element {
    let mut basic_action = use_signal(|| "No action yet");
    let mut icon_action = use_signal(|| "No action yet");
    rsx! {
        section { id: "context-menu-item-examples",
            h2 { "ContextMenuItem — Basic" }
            ContextMenu { label: "Item actions",
                menu_content: rsx! {
                    ContextMenuItem { label: "Edit", description: Some("Modify this item".into()), onclick: move |_| basic_action.set("Edit requested") }
                    ContextMenuItem { label: "Duplicate", description: Some("Create a copy".into()), onclick: move |_| basic_action.set("Duplicate requested") }
                    ContextMenuItem { label: "Delete", description: Some("This action cannot be undone".into()), onclick: move |_| basic_action.set("Delete requested") }
                },
                RightClickArea {}
            }
            output { id: "context-menu-item-result", "{basic_action}" }
        }
        section { id: "context-menu-item-showcase",
            h2 { "ContextMenuItem" }
            ContextMenu { label: "Item actions with icons",
                menu_content: rsx! {
                    ContextMenuItem { label: "Edit", description: Some("Modify this item".into()), onclick: move |_| icon_action.set("Edit requested"),
                        icon: rsx! { MenuGlyph {
                            path { d: "M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7" }
                            path { d: "M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z" }
                        } },
                    }
                    ContextMenuItem { label: "Duplicate", description: Some("Create a copy".into()), onclick: move |_| icon_action.set("Duplicate requested"),
                        icon: rsx! { MenuGlyph {
                            rect { x: "9", y: "9", width: "13", height: "13", rx: "2" }
                            path { d: "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" }
                        } },
                    }
                    ContextMenuItem { label: "Share", onclick: move |_| icon_action.set("Share requested"),
                        icon: rsx! { MenuGlyph {
                            circle { cx: "18", cy: "5", r: "3" }
                            circle { cx: "6", cy: "12", r: "3" }
                            circle { cx: "18", cy: "19", r: "3" }
                            line { x1: "8.59", y1: "13.51", x2: "15.42", y2: "17.49" }
                            line { x1: "15.41", y1: "6.51", x2: "8.59", y2: "10.49" }
                        } },
                    }
                    ContextMenuItem { label: "Delete", description: Some("This action cannot be undone".into()), onclick: move |_| icon_action.set("Delete requested"),
                        icon: rsx! { MenuGlyph {
                            polyline { points: "3 6 5 6 21 6" }
                            path { d: "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" }
                        } },
                    }
                },
                RightClickArea {}
            }
            output { "{icon_action}" }
        }
    }
}

#[component]
fn RightClickArea() -> Element {
    rsx! {
        div { style: "padding:48px;border:2px dashed var(--color-border);border-radius:8px;text-align:center;color:var(--color-text-secondary);user-select:none",
            "Right-click this area"
        }
    }
}

#[component]
fn MenuGlyph(children: Element) -> Element {
    rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
            stroke_linecap: "round", stroke_linejoin: "round", {children}
        }
    }
}
