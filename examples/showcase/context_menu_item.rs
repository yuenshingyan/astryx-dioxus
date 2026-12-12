use dioxus::prelude::*;

use astryx_dioxus::{
    ContextMenu, ContextMenuItem, DropdownMenuItemTarget, DropdownMenuItemVariant, ElementSize,
    Icon, LinkProvider, LinkRenderProps, SizeProvider,
};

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
        ItemStates {}
    }
}

#[component]
fn ItemStates() -> Element {
    let mut copies = use_signal(|| 0);
    let mut result = use_signal(|| "No action yet");
    let mut has_fragment_at_selection = use_signal(|| None::<bool>);
    let mut is_action_mounted = use_signal(|| false);
    let mut is_link_mounted = use_signal(|| false);
    let copy_label = if copies() == 0 {
        "Copy title"
    } else {
        "Copied"
    };
    rsx! {
        section { id: "context-menu-item-states",
            h2 { "Context menu item states" }
            LinkProvider { component: Callback::new(item_link),
                ContextMenu { label: "File actions", menu_content: rsx! {
                    ContextMenuItem { id: "context-item-copy", label: rsx! { strong { "{copy_label}" } },
                        description: Some(rsx! { em { "Copy the document title" } }.into()),
                        "data-row-purpose": "copy",
                        has_close_on_select: false,
                        attributes: vec![onmounted(move |event| {
                            is_action_mounted.set(is_mounted_row(event, "context-item-copy", "DIV"));
                        })],
                        onclick: move |_| copies += 1,
                        end_content: rsx! { span { "Title only" } },
                    }
                    ContextMenuItem { id: "context-item-disabled", label: "Unavailable details",
                        is_disabled: true, href: "#context-item-destination".to_owned(),
                        onclick: move |_| result.set("Disabled link acted"),
                    }
                    ContextMenuItem { id: "context-item-link", label: "View details",
                        "data-row-purpose": "details",
                        href: "#context-item-destination".to_owned(),
                        attributes: vec![onmounted(move |event| {
                            is_link_mounted.set(is_mounted_row(event, "context-item-link", "A"));
                        })],
                        onclick: move |_| {
                            has_fragment_at_selection.set(has_location_fragment());
                            result.set("Details selected");
                        },
                    }
                    ContextMenuItem { id: "context-item-new-tab", label: "Open details in a new tab",
                        href: "#context-item-destination".to_owned(), target: DropdownMenuItemTarget::NewTab,
                        onclick: move |_| result.set("New tab selected"),
                    }
                    ContextMenuItem { id: "context-item-delete", label: "Delete title",
                        description: Some("This action cannot be undone".into()),
                        icon: rsx! { Icon { icon: "check" } }, variant: DropdownMenuItemVariant::Destructive,
                        onclick: move |_| result.set("Delete selected"),
                    }
                },
                    RightClickArea {}
                }
            }
            button { id: "context-item-after", r#type: "button", onclick: move |_| {
                copies.set(0);
                result.set("No action yet");
                has_fragment_at_selection.set(None);
            }, "Reset results" }
            output { id: "context-item-copies", "{copies}" }
            output { id: "context-item-action-result",
                "data-has-fragment-at-selection": has_fragment_at_selection().map(|value| value.to_string()),
                "{result}"
            }
            output { id: "context-item-mounted", "{is_action_mounted}/{is_link_mounted}" }
            p { id: "context-item-destination", "File details" }
        }
        section { id: "context-menu-item-sizes",
            h2 { "Context menu item sizes" }
            SizeProvider { size: ElementSize::Small, DensityMenu { id: "context-item-sm", label: "Small items" } }
            DensityMenu { id: "context-item-md", label: "Default items" }
            SizeProvider { size: ElementSize::Large, DensityMenu { id: "context-item-lg", label: "Large items" } }
        }
    }
}

fn has_location_fragment() -> Option<bool> {
    #[cfg(target_arch = "wasm32")]
    {
        let hash = web_sys::window()?.location().hash().ok()?;
        Some(!hash.is_empty())
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        None
    }
}

fn is_mounted_row(event: MountedEvent, id: &str, tag: &str) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        event
            .data()
            .downcast::<web_sys::Element>()
            .is_some_and(|row| {
                row.id() == id
                    && row.tag_name() == tag
                    && row.get_attribute("role").as_deref() == Some("menuitem")
            })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (event, id, tag);
        false
    }
}

fn item_link(props: LinkRenderProps) -> Element {
    // DropdownMenuItem passes the host mount listener in attributes. A second
    // listener on the anchor could mask that listener in Dioxus.
    rsx! {
        a { href: props.href, target: props.target, rel: props.rel,
            onclick: props.onclick, onkeydown: props.onkeydown,
            "data-link-adapter": "example", ..props.attributes, {props.children}
        }
    }
}

#[component]
fn DensityMenu(id: &'static str, label: &'static str) -> Element {
    rsx! {
        div { id,
            ContextMenu { label: label.to_owned(), menu_content: rsx! { ContextMenuItem { label: "View details" } },
                RightClickArea {}
            }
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
