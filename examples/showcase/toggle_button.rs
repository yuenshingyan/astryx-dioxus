use std::future::Future;
use std::pin::Pin;

use dioxus::document::Eval;
use dioxus::prelude::*;

use astryx_dioxus::{Icon, ToggleButton, ToggleButtonGroup, ToggleButtonGroupSelection};

const SECONDARY: &str = "var(--color-icon-secondary)";
const ACCENT: &str = "var(--color-accent)";
const STAR: &str = "m12 3 2.8 5.7 6.2.9-4.5 4.4 1 6.2-5.5-3-5.5 3 1-6.2L3 9.6l6.2-.9Z";
const BOOKMARK: &str = "M6 4h12v16l-6-4-6 4Z";
const HEART: &str = "M12 20 4.5 12.5A5 5 0 0 1 12 6a5 5 0 0 1 7.5 6.5Z";
const BELL: &str = "M5 17h14l-2-3V9a5 5 0 0 0-10 0v5Zm5 3h4";
const BELL_OFF: &str = "m3 3 18 18M9 5a5 5 0 0 1 8 4v4M7 10v4l-2 3h12m-7 3h4";
const EYE: &str = "M2 12q10-14 20 0-10 14-20 0Zm13 0a3 3 0 1 0-6 0 3 3 0 0 0 6 0Z";
const EYE_OFF: &str = "m3 3 18 18M9 7q7-3 13 5l-3 3M5 9l-3 3q6 8 13 5";
const BOLD: &str = "M8 12h5a3.5 3.5 0 0 1 0 7H8V5h4.5a3.5 3.5 0 0 1 0 7";
const ITALIC: &str = "M10 5h8m-5 0-3 14m-4 0h8";
const UNDERLINE: &str = "M7 4v7a5 5 0 0 0 10 0V4M6 20h12";
const STRIKE: &str = "M17 7c-2-4-10-3-10 1 0 1 1 2 2 2m6 4c4 1 2 6-3 6-3 0-5-1-6-3M4 12h16";
const LINK: &str = "m10 14 4-4m0-3 2-2a3 3 0 0 1 4 4l-3 3m-3 5-2 2a3 3 0 0 1-4-4l3-3";

fn artwork(shape: &str, is_filled: bool, color: Option<&str>) -> Element {
    rsx! {
        Icon { color: color.map(str::to_owned), icon: rsx! {
            svg { view_box: "0 0 24 24", fill: if is_filled { "currentColor" } else { "none" },
                path { d: shape, stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round" }
            }
        } }
    }
}

#[component]
fn IconToggle(
    label: &'static str,
    shape: &'static str,
    #[props(default)] is_filled_when_pressed: bool,
    #[props(default)] is_initially_pressed: bool,
    #[props(default)] pressed_color: Option<&'static str>,
) -> Element {
    let mut is_pressed = use_signal(|| is_initially_pressed);
    rsx! {
        ToggleButton { label, is_pressed: is_pressed(),
            icon: artwork(shape, false, pressed_color.map(|_| SECONDARY)),
            pressed_icon: artwork(shape, is_filled_when_pressed, pressed_color),
            on_pressed_change: move |(next, _)| is_pressed.set(next),
        }
    }
}

#[component]
fn ToggleButtonLabel() -> Element {
    let mut is_visible = use_signal(|| true);
    let mut filters = use_signal(Vec::new);
    rsx! {
        h3 { "ToggleButton — Label" }
        p { "Standalone with label and icon" }
        ToggleButton { id: "toggle-visibility", label: "Visible", is_pressed: is_visible(),
            icon: artwork(EYE, false, None), pressed_icon: artwork(EYE_OFF, false, None),
            on_pressed_change: move |(next, _)| is_visible.set(next),
            if is_visible() { "Visible" } else { "Hidden" }
        }
        p { "Labeled group — filter toolbar" }
        ToggleButtonGroup { label: "Filters", selection: ToggleButtonGroupSelection::Multiple {
            values: filters(), onchange: EventHandler::new(move |next| filters.set(next)),
        },
            ToggleButton { value: "filter", label: "Filter", icon: artwork("M3 4h18l-7 8v6l-4 2v-8Z", false, None), "Filter" }
            ToggleButton { value: "nearby", label: "Nearby", icon: artwork("M19 9c0 5-7 12-7 12S5 14 5 9a7 7 0 1 1 14 0Zm-4 0a3 3 0 1 0-6 0 3 3 0 0 0 6 0Z", false, None), "Nearby" }
        }
    }
}

#[component]
fn ToggleButtonGroupExample() -> Element {
    let mut view = use_signal(|| Some("list".to_owned()));
    let mut formats = use_signal(|| vec!["bold".to_owned()]);
    rsx! {
        h3 { "ToggleButton — Group" }
        p { "Single selection" }
        ToggleButtonGroup { label: "View mode", selection: ToggleButtonGroupSelection::Single {
            value: view(), onchange: EventHandler::new(move |next| view.set(next)),
        },
            ToggleButton { value: "list", label: "List view", is_icon_only: true,
                icon: artwork("M8 6h12M8 12h12M8 18h12M4 6h.1M4 12h.1M4 18h.1", false, None) }
            ToggleButton { value: "grid", label: "Grid view", is_icon_only: true,
                icon: artwork("M4 4h6v6H4Zm10 0h6v6h-6ZM4 14h6v6H4Zm10 0h6v6h-6Z", false, None) }
            ToggleButton { value: "table", label: "Table view", is_icon_only: true,
                icon: artwork("M3 4h18v16H3Zm0 6h18m-12 0v10m6-10v10M3 15h18", false, None) }
        }
        p { "Multiple selections" }
        ToggleButtonGroup { label: "Text formatting", selection: ToggleButtonGroupSelection::Multiple {
            values: formats(), onchange: EventHandler::new(move |next| formats.set(next)),
        },
            for (value, label, shape) in [("bold", "Bold", BOLD), ("italic", "Italic", ITALIC), ("underline", "Underline", UNDERLINE), ("strikethrough", "Strikethrough", STRIKE)] {
                ToggleButton { key: "{value}", value, label, is_icon_only: true, icon: artwork(shape, false, None) }
            }
        }
    }
}

fn pending_request(
    next: bool,
    mut requests: Signal<Vec<Eval>>,
    mut events: Signal<String>,
) -> Pin<Box<dyn Future<Output = ()>>> {
    Box::pin(async move {
        events.write().push_str(&format!("action:{next};"));
        let response = document::eval("await dioxus.recv(); return true;");
        requests.write().push(response);
        let _ = response.await;
        events.write().push_str(&format!("settled:{next};"));
    })
}

#[component]
fn ToggleButtonActionExample() -> Element {
    let mut requests = use_signal(Vec::<Eval>::new);
    let mut events = use_signal(String::new);
    let mut is_local = use_signal(|| false);
    let mut selection = use_signal(|| Some("grid".to_owned()));
    use_drop(move || {
        if let Ok(requests) = requests.try_peek() {
            for response in requests.iter() {
                let _ = response.send(false);
            }
        }
    });
    rsx! {
        details { id: "toggle-action-example",
            summary { "ToggleButton — Actions" }
            p { "Preview a new setting, then finish the simulated request. Finishing ends the preview without changing the saved setting." }
            ToggleButton { id: "toggle-action", label: "Preview notifications",
                on_pressed_change: move |(next, _)| events.write().push_str(&format!("change:{next};")),
                pressed_change_action: move |next| pending_request(next, requests, events),
            }
            ToggleButton { id: "toggle-action-only", label: "Preview pinning", is_pressed: true,
                icon: artwork(BOOKMARK, false, None),
                pressed_change_action: move |next| pending_request(next, requests, events),
            }
            button { id: "toggle-finish-action", r#type: "button", disabled: requests.read().is_empty(),
                onclick: move |_| {
                    if let Some(request) = requests.write().pop() {
                        let _ = request.send(true);
                    }
                },
                "Finish latest request"
            }
            p { "A change can also be handled locally without starting the Action." }
            ToggleButton { id: "toggle-prevent-action", label: "Keep local", is_pressed: is_local(),
                on_pressed_change: move |(next, event): (bool, MouseEvent)| {
                    event.prevent_default();
                    is_local.set(next);
                    events.write().push_str(&format!("local:{next};"));
                },
                pressed_change_action: move |next| pending_request(next, requests, events),
            }
            ToggleButtonGroup { label: "Preview layout", selection: ToggleButtonGroupSelection::Single {
                value: selection(), onchange: EventHandler::new(move |next| selection.set(next)),
            },
                ToggleButton { id: "toggle-action-group-member", value: "grid", label: "Preview grid",
                    on_pressed_change: move |(next, _)| events.write().push_str(&format!("member:{next};")),
                    pressed_change_action: move |next| pending_request(next, requests, events),
                }
            }
            p { id: "toggle-action-events", "{events}" }
        }
    }
}

#[component]
pub(super) fn ToggleButtonExamples() -> Element {
    let mut is_muted = use_signal(|| false);
    let mut is_icon_swap_muted = use_signal(|| false);
    rsx! {
        section { id: "toggle-button-examples", "data-astryx-theme": "neutral",
            h2 { "ToggleButton" }
            h3 { "Toggle Button" }
            div { style: "display:flex;align-items:center;gap:var(--spacing-3);flex-wrap:wrap",
                IconToggle { label: "Favorite", shape: STAR, is_filled_when_pressed: true }
                IconToggle { label: "Bookmark", shape: BOOKMARK, is_filled_when_pressed: true, is_initially_pressed: true }
                ToggleButton { id: "toggle-width-probe", label: "Notifications", is_pressed: is_muted(),
                    icon: artwork(BELL, false, None), pressed_icon: artwork(BELL_OFF, false, None),
                    on_pressed_change: move |(next, _)| is_muted.set(next), "Notifications"
                }
            }
            h3 { "ToggleButton — Color" }
            p { "Toolbar" }
            div { style: "display:flex;gap:var(--spacing-1);flex-wrap:wrap",
                IconToggle { label: "Bold", shape: BOLD, pressed_color: ACCENT, is_initially_pressed: true }
                IconToggle { label: "Italic", shape: ITALIC, pressed_color: ACCENT }
                IconToggle { label: "Underline", shape: UNDERLINE, pressed_color: ACCENT, is_initially_pressed: true }
                IconToggle { label: "Strikethrough", shape: STRIKE, pressed_color: ACCENT }
                IconToggle { label: "Link", shape: LINK, pressed_color: ACCENT }
            }
            p { "Reactions" }
            div { style: "display:flex;gap:var(--spacing-2);flex-wrap:wrap",
                IconToggle { label: "Star", shape: STAR, is_filled_when_pressed: true, pressed_color: "var(--color-text-yellow)" }
                IconToggle { label: "Like", shape: HEART, is_filled_when_pressed: true, pressed_color: "var(--color-text-red)" }
                IconToggle { label: "Save", shape: BOOKMARK, is_filled_when_pressed: true, pressed_color: "var(--color-text-blue)", is_initially_pressed: true }
                IconToggle { label: "Follow", shape: BELL, pressed_color: ACCENT }
            }
            ToggleButtonGroupExample {}
            h3 { "ToggleButton — Icon Swap" }
            p { "Outline → solid icon swap on press" }
            div { style: "display:flex;align-items:center;gap:var(--spacing-3);flex-wrap:wrap",
                IconToggle { label: "Favorite", shape: STAR, is_filled_when_pressed: true }
                IconToggle { label: "Bookmark", shape: BOOKMARK, is_filled_when_pressed: true, is_initially_pressed: true }
                ToggleButton { label: "Mute notifications", is_icon_only: true, is_pressed: is_icon_swap_muted(),
                    icon: artwork(BELL, false, None), pressed_icon: artwork(BELL_OFF, false, None),
                    on_pressed_change: move |(next, _)| is_icon_swap_muted.set(next),
                }
            }
            ToggleButtonLabel {}
            h3 { "ToggleButton — States" }
            for (name, is_pressed, is_disabled, is_loading) in [("Default", false, false, false), ("Pressed", true, false, false), ("Disabled", false, true, false), ("Loading", false, false, true)] {
                div { key: "{name}",
                    p { "{name}" }
                    div { style: "display:flex;align-items:center;gap:var(--spacing-3);flex-wrap:wrap",
                        for is_icon_only in [false, true] {
                            ToggleButton { key: "{is_icon_only}", label: "Favorite", is_pressed, is_disabled, is_loading, is_icon_only,
                                icon: artwork(STAR, false, None), pressed_icon: artwork(STAR, true, None),
                                if !is_icon_only { "Favorite" }
                            }
                        }
                    }
                }
            }
            ToggleButtonActionExample {}
        }
    }
}
