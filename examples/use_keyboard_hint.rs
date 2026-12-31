//! Composite navigation with an application-owned action and a passive hint.

use dioxus::prelude::*;

use astryx_dioxus::{
    KeyboardHintOrientation, ListFocusOrientation, STYLES, UseKeyboardHintOptions,
    UseListFocusOptions, use_keyboard_hint, use_list_focus,
};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut generation = use_signal(|| 0_u64);
    rsx! {
        document::Style { "{STYLES}" }
        main { "data-astryx-theme": "neutral", style: "padding:2rem;display:grid;gap:2rem",
            h1 { "Keyboard navigation hints" }
            p { "Tab into a toolbar. Arrows move between actions. The hint stays until navigation, Escape, or focus leaves." }
            button { r#type: "button", onclick: move |_| generation.set(generation().saturating_add(1)), "Create new toolbar instances" }
            for key in [generation()] {
                div { key: "{key}", style: "display:grid;gap:2rem",
                    HintToolbar { title: "Horizontal actions", orientation: KeyboardHintOrientation::Horizontal, is_enabled: true }
                    HintToolbar { title: "Vertical actions", orientation: KeyboardHintOrientation::Vertical, is_enabled: true }
                    HintToolbar { title: "All arrow keys", orientation: KeyboardHintOrientation::Both, is_enabled: true }
                    HintToolbar { title: "Hint disabled", orientation: KeyboardHintOrientation::Horizontal, is_enabled: false }
                }
            }
        }
    }
}

#[component]
fn HintToolbar(
    title: &'static str,
    orientation: KeyboardHintOrientation,
    is_enabled: bool,
) -> Element {
    let mut selected = use_signal(|| "No action selected".to_owned());
    let hint = use_keyboard_hint(UseKeyboardHintOptions {
        orientation,
        is_enabled,
        ..Default::default()
    });
    let navigation = use_list_focus(UseListFocusOptions {
        orientation: match orientation {
            KeyboardHintOrientation::Horizontal => ListFocusOrientation::Horizontal,
            KeyboardHintOrientation::Vertical => ListFocusOrientation::Vertical,
            KeyboardHintOrientation::Both => ListFocusOrientation::Both,
        },
        item_selector: "button".to_owned(),
        boundary_selector: Some("[role=toolbar]".to_owned()),
        has_roving_tab_index: true,
        ..Default::default()
    });
    let direction = if orientation == KeyboardHintOrientation::Vertical {
        "column"
    } else {
        "row"
    };
    rsx! {
        section {
            h2 { "{title}" }
            div { role: "toolbar", "aria-label": title,
                style: "display:flex;flex-direction:{direction};gap:1rem;align-items:start",
                onmounted: move |event| { hint.on_mounted.call(event.clone()); navigation.list_ref.call(event); },
                onfocusin: move |event| { navigation.handle_focus.call(event.clone()); hint.on_focus.call(event); },
                onfocusout: move |event| hint.on_blur.call(event),
                onkeydown: move |event| { hint.on_key_down.call(event.clone()); navigation.handle_key_down.call(event); },
                for label in ["Open", "Save", "Share"] {
                    button { r#type: "button", onclick: move |_| selected.set(format!("{label} selected")), "{label}" }
                }
                {hint.hint_element}
            }
            p { role: "status", "{selected}" }
        }
    }
}
