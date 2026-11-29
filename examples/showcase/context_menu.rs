use dioxus::prelude::*;

use astryx_dioxus::{
    ContextMenu, ContextMenuDivider, ContextMenuGroup, ContextMenuItem, ContextMenuProps,
    DropdownMenu, DropdownMenuItemVariant, DropdownMenuPresentation, DropdownMenuSubMenu,
    ElementSize, SizeValue,
};

const CONTEXT_TARGET: &str = "padding:48px;border:2px dashed var(--color-border-emphasized);border-radius:8px;text-align:center;color:var(--color-text-secondary)";

fn editing_rows(mut action: Signal<&'static str>, is_basic: bool) -> Element {
    rsx! {
        for label in ["Cut", "Copy", "Paste"] {
            ContextMenuItem { key: "{label}", label, has_close_on_select: is_basic || label != "Paste",
                onclick: move |_| action.set(label)
            }
        }
        if is_basic {
            ContextMenuDivider {}
            ContextMenuItem { label: "Delete", onclick: move |_| action.set("Delete") }
        }
    }
}

fn document_rows(mut action: Signal<&'static str>) -> Element {
    let entries = [
        (
            "Rename document",
            "Change the title shown to collaborators.",
            "m4 16-1 5 5-1L20 8l-4-4ZM14 6l4 4",
        ),
        (
            "Duplicate document",
            "Create a copy in the same workspace.",
            "M8 8h12v13H8zM4 16V3h12",
        ),
        (
            "Share document",
            "Invite people or copy a share link.",
            "M12 15V3m-4 4 4-4 4 4M7 11H4v10h16V11h-3",
        ),
        (
            "Delete document",
            "Move this document to the trash.",
            "M4 7h16m-11 0V3h6v4M6 7l1 14h10l1-14m-8 4v6m4-6v6",
        ),
    ];
    rsx! {
        for (label, description, path) in entries {
            ContextMenuItem { key: "{label}", label, description: Some(description.into()),
                variant: if label == "Delete document" { DropdownMenuItemVariant::Destructive } else { DropdownMenuItemVariant::Default },
                onclick: move |_| action.set(label),
                icon: rsx! {
                    svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", "aria-hidden": "true",
                        path { d: path, stroke_linecap: "round", stroke_linejoin: "round" }
                    }
                },
            }
        }
    }
}

#[component]
pub(super) fn ContextMenuExamples() -> Element {
    let showcase_action = use_signal(|| "No action selected");
    let basic_action = use_signal(|| "No action selected");
    let document_action = use_signal(|| "No action selected");
    let mut nested_action = use_signal(|| "No action selected");
    let mut is_disabled = use_signal(|| false);
    let mut changes = use_signal(Vec::<bool>::new);
    let showcase = editing_rows(showcase_action, false);
    let basic = editing_rows(basic_action, true);
    let document = document_rows(document_action);
    rsx! {
        section { id: "context-menu-examples",
            h2 { "ContextMenu" }
            ContextMenu { label: "Editing actions", presentation: DropdownMenuPresentation::Adaptive, menu_content: showcase.clone(),
                div { id: "context-menu-demo-area", style: CONTEXT_TARGET, "Long-press or right-click this area" }
            }
            DropdownMenu { label: "Editing actions", {showcase} }
            output { id: "context-menu-demo-result", "{showcase_action()}" }

            section { id: "context-menu-basic",
                h3 { "ContextMenu — Basic" }
                ContextMenu { presentation: DropdownMenuPresentation::Adaptive, menu_content: basic.clone(),
                    div { id: "context-menu-basic-area", style: CONTEXT_TARGET, "Long-press or right-click this area" }
                }
                DropdownMenu { label: "Basic actions", {basic} }
                output { id: "context-menu-basic-result", "{basic_action()}" }
            }

            section { id: "context-menu-bottom-sheet",
                h3 { "ContextMenu — Bottom Sheet" }
                ContextMenu { label: "Document actions", presentation: DropdownMenuPresentation::BottomSheet, menu_content: document.clone(),
                    div { id: "context-menu-document-area", style: "display:flex;flex-direction:column;gap:8px;padding:32px;border:1px solid var(--color-border-emphasized);border-radius:12px",
                        strong { "Quarterly plan" }
                        span { "Long-press on touch or right-click for document actions." }
                    }
                }
                p { "Keep a visible trigger so important actions are available without a long-press or right-click." }
                DropdownMenu { label: "Document actions", {document} }
                output { id: "context-menu-document-result", "{document_action()}" }
            }

            section { id: "context-menu-nested",
                h3 { "Inline context target with nested actions" }
                div {
                    "Open the context menu on "
                    ContextMenu { presentation: DropdownMenuPresentation::Adaptive, trigger_as: ContextMenuProps::INLINE_TRIGGER,
                        trigger_xstyle: "text-decoration:underline", size: ElementSize::Large, menu_width: SizeValue::from(240),
                        is_disabled: is_disabled(), on_open_change: move |open| changes.write().push(open),
                        menu_content: rsx! {
                            ContextMenuGroup { title: rsx! { "File actions" },
                                ContextMenuItem { label: "Rename", is_disabled: true, onclick: move |_| nested_action.set("Rename") }
                                DropdownMenuSubMenu { label: "Export",
                                    ContextMenuItem { label: "Text file", onclick: move |_| nested_action.set("Text file") }
                                }
                            }
                        },
                        span { id: "context-menu-nested-area", "quarterly report" }
                    }
                    "."
                }
                button { r#type: "button", onclick: move |_| nested_action.set("Text file"), "Export text file" }
                button { id: "context-menu-disable", r#type: "button", "aria-pressed": is_disabled(),
                    onclick: move |_| { let value = !is_disabled(); is_disabled.set(value); }, "Disable custom context menu"
                }
                output { id: "context-menu-nested-result", "{nested_action()}" }
                output { id: "context-menu-transitions", "{changes():?}" }
            }
        }
    }
}
