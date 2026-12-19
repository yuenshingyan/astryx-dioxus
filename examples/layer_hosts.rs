use dioxus::prelude::*;

use astryx_dioxus::{Dialog, HoverCardOptions, STYLES, use_hover_card};

fn main() {
    dioxus::launch(App);
}

#[derive(Clone, Copy, PartialEq)]
enum HostKind {
    Safe,
    Phrasing,
    Structural,
}

#[component]
fn HostProbe(name: String, kind: HostKind) -> Element {
    let mut activations = use_signal(|| 0);
    let card = use_hover_card(HoverCardOptions {
        delay: 0,
        hide_delay: 0,
        label: Some(format!("{name} preview")),
        ..Default::default()
    });
    let show = card.clone();
    let trigger = rsx! {
        button { id: card.r#ref().to_owned(), "data-host-trigger": name.clone(), onclick: move |_| show.show(), "Show {name}" }
    };
    let surface = card.render_hover_card(rsx! {
        button { "data-host-action": name.clone(), onclick: move |_| activations += 1, "Act in {name}" }
        output { "data-host-count": name.clone(), "{activations()}" }
    });
    match kind {
        HostKind::Safe => rsx! {
            div { "data-host-inline": name.clone(), {trigger} {surface} }
        },
        HostKind::Phrasing => rsx! {
            p { "data-host-unsafe": name.clone(),
                strong { {trigger} {surface} }
            }
        },
        HostKind::Structural => rsx! {
            {trigger}
            ul { "data-host-unsafe": name.clone(), {surface} }
        },
    }
}

#[component]
fn NestedHostProbe() -> Element {
    let card = use_hover_card(HoverCardOptions {
        delay: 0,
        hide_delay: 60,
        label: Some("nested-outer preview".to_owned()),
        ..Default::default()
    });
    let show = card.clone();
    rsx! {
        div { "data-host-inline": "nested-outer",
            button { id: card.r#ref().to_owned(), "data-host-trigger": "nested-outer", onclick: move |_| show.show(), "Show outer preview" }
            {card.render_hover_card(rsx! { HostProbe { name: "nested-inner", kind: HostKind::Phrasing } })}
        }
    }
}

#[component]
fn App() -> Element {
    let mut has_managed_probe = use_signal(|| false);
    let mut has_owned_probe = use_signal(|| false);
    let mut has_nested_probe = use_signal(|| false);
    let mut is_modal_open = use_signal(|| false);
    let mut has_modal_probe = use_signal(|| true);
    rsx! {
        document::Style { {STYLES} }
        main {
            h1 { "Layer safe-host boundary" }
            section { id: "host-safe", HostProbe { name: "safe", kind: HostKind::Safe } }
            section { id: "host-phrasing", style: "--host-probe:retained",
                HostProbe { name: "phrasing", kind: HostKind::Phrasing }
                button { id: "host-phrasing-tail", "Following page action" }
            }
            section { id: "host-structural", HostProbe { name: "structural", kind: HostKind::Structural } }
            section { id: "host-managed-safe", style: "--host-probe:managed",
                button { id: "host-managed-toggle", onclick: move |_| has_managed_probe.toggle(), "Toggle managed probe" }
                div { id: "host-managed",
                    if has_managed_probe() { HostProbe { name: "managed", kind: HostKind::Phrasing } }
                }
            }
            section { id: "host-owned-safe",
                button { id: "host-owned-toggle", onclick: move |_| has_owned_probe.toggle(), "Toggle owned probe" }
                div { id: "host-owned-managed",
                    div { id: "host-owned-popup",
                        if has_owned_probe() { HostProbe { name: "owned", kind: HostKind::Phrasing } }
                    }
                }
            }
            section { id: "host-nested-safe",
                button { id: "host-nested-toggle", onclick: move |_| has_nested_probe.toggle(), "Toggle nested probes" }
                div { id: "host-nested-managed",
                    if has_nested_probe() { NestedHostProbe {} }
                }
            }
            button { id: "host-modal-open", onclick: move |_| { has_modal_probe.set(true); is_modal_open.set(true); }, "Open modal" }
            table { tbody { tr { td {
                Dialog { is_open: is_modal_open(), on_open_change: move |next| is_modal_open.set(next), label: "Host modal",
                    button { id: "host-modal-remove", onclick: move |_| has_modal_probe.set(false), "Remove modal probe" }
                    if has_modal_probe() { HostProbe { name: "modal", kind: HostKind::Phrasing } }
                }
            } } } }
        }
    }
}
