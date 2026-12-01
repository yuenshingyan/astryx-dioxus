use astryx_dioxus::{ListFocusOrientation, UseListFocusOptions, use_list_focus};
use dioxus::prelude::*;

#[component]
pub(super) fn UseListFocusExamples() -> Element {
    rsx! {
        section { id: "use-list-focus-examples",
            h2 { "useListFocus" }
            MenuExample {}
            ToolbarExample {}
            TabStripExample {}
            ListboxExample {}
            SegmentedExample {}
        }
    }
}

#[component]
fn MenuExample() -> Element {
    let mut is_open = use_signal(|| false);
    let mut trigger = use_signal(|| None::<MountedEvent>);
    let close = use_callback(move |()| {
        is_open.set(false);
        if let Some(mounted) = trigger.peek().clone() {
            spawn(async move {
                let _ = mounted.set_focus(true).await;
            });
        }
    });
    let focus = use_list_focus(UseListFocusOptions {
        on_escape: Some(close),
        ..UseListFocusOptions::default()
    });
    let menu = focus.clone();
    use_effect(move || {
        if is_open() {
            menu.focus_first();
        }
    });
    rsx! {
        h3 { "Vertical dropdown menu" }
        button { id: "list-focus-menu-trigger", r#type: "button", aria_haspopup: "menu",
            aria_controls: "list-focus-menu", aria_expanded: if is_open() { "true" } else { "false" },
            onmounted: move |event| trigger.set(Some(event)),
            onclick: move |_| is_open.toggle(), "Document actions"
        }
        div { id: "list-focus-menu", role: "menu", aria_labelledby: "list-focus-menu-trigger",
            hidden: !is_open(), onmounted: focus.list_ref, onkeydown: focus.handle_key_down,
            onfocusin: focus.handle_focus,
            button { id: "list-focus-rename", role: "menuitem", r#type: "button", tabindex: -1,
                onclick: move |_| close.call(()), "Rename"
            }
            button { role: "menuitem", r#type: "button", tabindex: -1, disabled: true, "Archive" }
            button { id: "list-focus-export", role: "menuitem", r#type: "button", tabindex: -1,
                onclick: move |_| close.call(()), "Export"
            }
        }
    }
}

#[component]
fn ToolbarExample() -> Element {
    let focus = use_list_focus(UseListFocusOptions {
        orientation: ListFocusOrientation::Horizontal,
        item_selector: "button, input, [contenteditable]".into(),
        has_roving_tab_index: true,
        has_caret_guard: true,
        ..UseListFocusOptions::default()
    });
    rsx! {
        h3 { "Horizontal toolbar with inline editors" }
        div { id: "list-focus-toolbar", role: "toolbar", aria_label: "Find and annotate",
            onmounted: focus.list_ref, onkeydown: focus.handle_key_down,
            onfocusin: focus.handle_focus,
            button { id: "list-focus-previous", r#type: "button", "Previous" }
            input { id: "list-focus-search", r#type: "text", aria_label: "Find text", value: "Astryx" }
            span { contenteditable: "true", role: "textbox", aria_label: "Annotation", "Draft" }
            button { r#type: "button", "Next" }
        }
    }
}

#[component]
fn TabStripExample() -> Element {
    const TABS: [&str; 2] = ["Overview", "Activity"];
    let mut selected = use_signal(|| 0);
    let focus = use_list_focus(UseListFocusOptions {
        orientation: ListFocusOrientation::Horizontal,
        item_selector: "[role=tab]".into(),
        has_roving_tab_index: true,
        ..UseListFocusOptions::default()
    });
    rsx! {
        h3 { "Horizontal tab strip" }
        div { role: "tablist", aria_label: "Document views",
            onmounted: focus.list_ref, onkeydown: focus.handle_key_down,
            onfocusin: focus.handle_focus,
            for (index, title) in TABS.into_iter().enumerate() {
                button { key: "{title}", id: "list-focus-tab-{index}", r#type: "button", role: "tab",
                    aria_selected: if selected() == index { "true" } else { "false" },
                    aria_controls: "list-focus-panel-{index}",
                    onclick: move |_| selected.set(index), "{title}"
                }
            }
        }
        for (index, title) in TABS.into_iter().enumerate() {
            div { key: "{title}", id: "list-focus-panel-{index}", role: "tabpanel", tabindex: 0,
                aria_labelledby: "list-focus-tab-{index}", hidden: selected() != index,
                "{title} content"
            }
        }
    }
}

#[component]
fn ListboxExample() -> Element {
    let mut selected = use_signal(|| 1);
    let focus = use_list_focus(UseListFocusOptions {
        item_selector: "[role=option]".into(),
        has_paging: true,
        has_roving_tab_index: true,
        wrap: false,
        ..UseListFocusOptions::default()
    });
    rsx! {
        h3 { "Paged listbox" }
        div { id: "list-focus-listbox", role: "listbox", aria_label: "Report month",
            style: "inline-size: 15rem; block-size: 8rem; overflow-y: auto",
            onmounted: focus.list_ref, onkeydown: focus.handle_key_down,
            onfocusin: focus.handle_focus,
            for month in 1..=12 {
                button { key: "{month}", r#type: "button", role: "option",
                    aria_selected: if selected() == month { "true" } else { "false" },
                    style: "display: block; inline-size: 100%; block-size: 2rem",
                    onclick: move |_| selected.set(month), "Month {month}"
                }
            }
        }
    }
}

#[component]
fn SegmentedExample() -> Element {
    let mut selected = use_signal(|| "Day");
    let focus = use_list_focus(UseListFocusOptions {
        orientation: ListFocusOrientation::Both,
        item_selector: "button".into(),
        has_roving_tab_index: true,
        ..UseListFocusOptions::default()
    });
    rsx! {
        h3 { "Segmented single-tab-stop composite" }
        div { id: "list-focus-segments", role: "group", aria_label: "Date range", style: "display: inline-flex",
            onmounted: focus.list_ref, onkeydown: focus.handle_key_down,
            onfocusin: focus.handle_focus,
            for label in ["Day", "Week", "Month"] {
                button { key: "{label}", r#type: "button",
                    aria_pressed: if selected() == label { "true" } else { "false" },
                    onclick: move |_| selected.set(label), "{label}"
                }
            }
        }
    }
}
