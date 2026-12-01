use dioxus::prelude::*;

use astryx_dioxus::{DropdownMenu, DropdownMenuItem, DropdownMenuItemVariant};

#[component]
pub(super) fn DropdownMenuItemExamples() -> Element {
    rsx! {
        DropdownMenuItemBasic {}
        DropdownMenuItemShowcase {}
    }
}

#[component]
fn DropdownMenuItemBasic() -> Element {
    let mut last_action = use_signal(|| "No action yet");
    rsx! {
        section { id: "dropdown-menu-item-examples",
            h2 { "DropdownMenuItem — Basic" }
            DropdownMenu { label: "Actions",
                DropdownMenuItem { label: "Edit", description: Some("Modify this item".into()), onclick: move |_| last_action.set("Edit requested") }
                DropdownMenuItem { label: "Duplicate", description: Some("Create a copy".into()), onclick: move |_| last_action.set("Duplicate requested") }
                DropdownMenuItem { label: "Delete", description: Some("This action cannot be undone".into()), onclick: move |_| last_action.set("Delete requested") }
            }
            output { "{last_action}" }
        }
    }
}

#[component]
fn DropdownMenuItemShowcase() -> Element {
    let mut last_action = use_signal(|| "No action yet");
    rsx! {
        section { id: "dropdown-menu-item-showcase",
            h2 { "DropdownMenuItem" }
            DropdownMenu { label: "Actions",
                DropdownMenuItem { label: "Edit", description: Some("Modify this item".into()), onclick: move |_| last_action.set("Edit requested"),
                    icon: rsx! { MenuGlyph {
                        path { d: "M11 4H4a2 2 0 0 0-2 2v14a2 2 0 0 0 2 2h14a2 2 0 0 0 2-2v-7" }
                        path { d: "M18.5 2.5a2.121 2.121 0 0 1 3 3L12 15l-4 1 1-4 9.5-9.5z" }
                    } },
                }
                DropdownMenuItem { label: "Duplicate", description: Some("Create a copy".into()), onclick: move |_| last_action.set("Duplicate requested"),
                    icon: rsx! { MenuGlyph {
                        rect { x: "9", y: "9", width: "13", height: "13", rx: "2" }
                        path { d: "M5 15H4a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2h9a2 2 0 0 1 2 2v1" }
                    } },
                }
                DropdownMenuItem { label: "Share", onclick: move |_| last_action.set("Share requested"),
                    icon: rsx! { MenuGlyph {
                        circle { cx: "18", cy: "5", r: "3" }
                        circle { cx: "6", cy: "12", r: "3" }
                        circle { cx: "18", cy: "19", r: "3" }
                        path { d: "m8.59 13.51 6.83 3.98M15.41 6.51l-6.82 3.98" }
                    } },
                }
                DropdownMenuItem { label: "Delete", description: Some("This action cannot be undone".into()), onclick: move |_| last_action.set("Delete requested"),
                    variant: DropdownMenuItemVariant::Destructive,
                    icon: rsx! { MenuGlyph {
                        polyline { points: "3 6 5 6 21 6" }
                        path { d: "M19 6v14a2 2 0 0 1-2 2H7a2 2 0 0 1-2-2V6m3 0V4a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2" }
                    } },
                }
            }
            output { "{last_action}" }
        }
    }
}

#[component]
fn MenuGlyph(children: Element) -> Element {
    rsx! {
        svg { width: "16", height: "16", view_box: "0 0 24 24", fill: "none",
            stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round",
            {children}
        }
    }
}
