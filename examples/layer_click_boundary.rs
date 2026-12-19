use dioxus::core::AttributeValue;
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;

use astryx_dioxus::{HoverCardOptions, STYLES, SelectableCard, use_hover_card};

const EVENTS: [&str; 21] = [
    "click",
    "auxclick",
    "dblclick",
    "contextmenu",
    "mousedown",
    "mouseup",
    "mousemove",
    "mouseover",
    "mouseout",
    "pointerdown",
    "pointerup",
    "pointermove",
    "pointerover",
    "pointerout",
    "pointercancel",
    "gotpointercapture",
    "lostpointercapture",
    "touchstart",
    "touchmove",
    "touchend",
    "touchcancel",
];
const ATTRIBUTES: [&str; 21] = [
    "onclick",
    "onauxclick",
    "ondblclick",
    "oncontextmenu",
    "onmousedown",
    "onmouseup",
    "onmousemove",
    "onmouseover",
    "onmouseout",
    "onpointerdown",
    "onpointerup",
    "onpointermove",
    "onpointerover",
    "onpointerout",
    "onpointercancel",
    "ongotpointercapture",
    "onlostpointercapture",
    "ontouchstart",
    "ontouchmove",
    "ontouchend",
    "ontouchcancel",
];

fn counter_attributes(mut counts: Signal<[usize; 21]>) -> Vec<Attribute> {
    ATTRIBUTES
        .into_iter()
        .enumerate()
        .map(|(index, name)| {
            Attribute::new(
                name,
                AttributeValue::listener(move |_: Event<PlatformEventData>| {
                    counts.write()[index] += 1;
                }),
                None,
                false,
            )
        })
        .collect()
}

fn main() {
    dioxus::launch(App);
}

#[derive(Clone, Copy, PartialEq)]
enum Host {
    Inline,
    Corrective,
}

#[component]
fn BoundaryProbe(name: String, host: Host) -> Element {
    let mut parents = use_signal(|| [0; 21]);
    let mut children = use_signal(|| [0; 21]);
    let mut keys = use_signal(|| 0);
    let mut wheels = use_signal(|| 0);
    let card = use_hover_card(HoverCardOptions {
        delay: 0,
        hide_delay: 0,
        label: Some(format!("{name} boundary")),
        ..Default::default()
    });
    let show = card.clone();
    let trigger = rsx! { button { id: card.r#ref().to_owned(), "data-boundary-trigger": name.clone(), onclick: move |_| show.show(), "Open {name}" } };
    let surface = card.render_hover_card(rsx! {
        button { "data-boundary-action": name.clone(), ..counter_attributes(children), "Inner action" }
        a { "data-boundary-link": name.clone(), href: "#boundary-navigation", "Native link" }
    });
    let content = match host {
        Host::Inline => rsx! { div { {trigger} {surface} } },
        Host::Corrective => rsx! { p { strong { {trigger} {surface} } } },
    };
    rsx! {
        section { "data-boundary-case": name.clone(),
            h2 { "{name}" }
            button { "data-boundary-reset": name.clone(), onclick: move |_| { parents.set([0; 21]); children.set([0; 21]); keys.set(0); wheels.set(0); }, "Reset counters" }
            div { "data-boundary-parent": name.clone(),
                onkeydown: move |_| keys += 1,
                onwheel: move |_| wheels += 1,
                ..counter_attributes(parents),
                {content}
                button { "data-boundary-outside": name.clone(), "Outside positive control" }
            }
            output { "data-boundary-parents": name.clone(), "{parents():?}" }
            output { "data-boundary-children": name.clone(), "{children():?}" }
            output { "data-boundary-keys": name.clone(), "{keys()}" }
            output { "data-boundary-wheels": name.clone(), "{wheels()}" }
        }
    }
}

#[component]
fn NestedProbe() -> Element {
    let mut ancestor = use_signal(|| 0);
    let outer = use_hover_card(HoverCardOptions {
        delay: 0,
        label: Some("Boundary outer".to_owned()),
        ..Default::default()
    });
    let show = outer.clone();
    rsx! {
        section {
            button { id: outer.r#ref().to_owned(), "data-boundary-outer": "", onclick: move |_| show.show(), "Open outer" }
            {outer.render_hover_card(rsx! {
                div { onclick: move |_| ancestor += 1,
                    BoundaryProbe { name: "nested", host: Host::Inline }
                }
            })}
            output { id: "boundary-outer-count", "{ancestor()}" }
        }
    }
}

#[component]
fn SelectableProbe() -> Element {
    let mut calls = use_signal(|| 0);
    let mut changes = use_signal(|| 0);
    rsx! {
        section {
            SelectableCard { label: "Boundary option", is_selected: false,
                onchange: move |_| changes += 1,
                onclick: move |_| calls += 1,
                BoundaryProbe { name: "selectable", host: Host::Inline }
            }
            output { id: "boundary-selectable-calls", "{calls()}" }
            output { id: "boundary-selectable-changes", "{changes()}" }
        }
    }
}

#[component]
fn App() -> Element {
    rsx! {
        document::Style { {STYLES} }
        main {
            h1 { "Layer framework-only press boundary" }
            p { "Synthetic event inventory and native trusted input are separate checks." }
            p { "Events: {EVENTS:?}" }
            BoundaryProbe { name: "inline", host: Host::Inline }
            BoundaryProbe { name: "corrective", host: Host::Corrective }
            NestedProbe {}
            SelectableProbe {}
        }
    }
}
