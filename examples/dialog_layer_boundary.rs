use dioxus::core::current_scope_id;
use dioxus::events::{
    onauxclick, onclick, oncontextmenu, ondoubleclick, ongotpointercapture, onlostpointercapture,
    onmousedown, onmousemove, onmouseout, onmouseover, onmouseup, onpointercancel, onpointerdown,
    onpointermove, onpointerout, onpointerover, onpointerup, ontouchcancel, ontouchend,
    ontouchmove, ontouchstart,
};
use dioxus::prelude::*;

use astryx_dioxus::{Dialog, DialogPurpose, STYLES};

fn main() {
    dioxus::launch(App);
}

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Modal,
    Inline,
}

#[derive(Clone, Copy)]
enum Phase {
    Child,
    Root,
    Ancestor,
    NestedChild,
    NestedRoot,
}

impl Phase {
    fn as_str(self) -> &'static str {
        match self {
            Self::Child => "child",
            Self::Root => "root",
            Self::Ancestor => "ancestor",
            Self::NestedChild => "nested-child",
            Self::NestedRoot => "nested-root",
        }
    }
}

fn record<T: 'static>(
    mut log: Signal<Vec<String>>,
    phase: Phase,
    name: &str,
    revision: usize,
    owner: ScopeId,
    event: &Event<T>,
) {
    let is_original_scope = current_scope_id() == owner;
    log.write().push(format!(
        "{}:{name}:v{revision}:scope={is_original_scope}:propagates={}:default={}",
        phase.as_str(),
        event.propagates(),
        event.default_action_enabled()
    ));
}

macro_rules! observed {
    ($constructor:ident, $ty:ty, $name:literal, $log:ident, $phase:ident, $revision:ident, $owner:ident) => {
        $constructor(move |event: $ty| record($log, $phase, $name, $revision, $owner, &event))
    };
}

fn attributes(
    mut log: Signal<Vec<String>>,
    phase: Phase,
    revision: usize,
    owner: ScopeId,
    should_cancel: Signal<bool>,
) -> Vec<Attribute> {
    vec![
        onclick(move |event: MouseEvent| {
            record(log, phase, "click", revision, owner, &event);
            let x = event.client_coordinates().x;
            log.write().push(format!("{}:click-x={x}", phase.as_str()));
            if matches!(phase, Phase::Root) && should_cancel() {
                event.prevent_default();
            }
        }),
        observed!(
            onauxclick,
            PointerEvent,
            "auxclick",
            log,
            phase,
            revision,
            owner
        ),
        observed!(
            ondoubleclick,
            MouseEvent,
            "dblclick",
            log,
            phase,
            revision,
            owner
        ),
        observed!(
            oncontextmenu,
            MouseEvent,
            "contextmenu",
            log,
            phase,
            revision,
            owner
        ),
        observed!(
            onmousedown,
            MouseEvent,
            "mousedown",
            log,
            phase,
            revision,
            owner
        ),
        observed!(
            onmouseup, MouseEvent, "mouseup", log, phase, revision, owner
        ),
        observed!(
            onmousemove,
            MouseEvent,
            "mousemove",
            log,
            phase,
            revision,
            owner
        ),
        observed!(
            onmouseover,
            MouseEvent,
            "mouseover",
            log,
            phase,
            revision,
            owner
        ),
        observed!(
            onmouseout, MouseEvent, "mouseout", log, phase, revision, owner
        ),
        observed!(
            onpointerdown,
            PointerEvent,
            "pointerdown",
            log,
            phase,
            revision,
            owner
        ),
        observed!(
            onpointerup,
            PointerEvent,
            "pointerup",
            log,
            phase,
            revision,
            owner
        ),
        observed!(
            onpointermove,
            PointerEvent,
            "pointermove",
            log,
            phase,
            revision,
            owner
        ),
        observed!(
            onpointerover,
            PointerEvent,
            "pointerover",
            log,
            phase,
            revision,
            owner
        ),
        observed!(
            onpointerout,
            PointerEvent,
            "pointerout",
            log,
            phase,
            revision,
            owner
        ),
        observed!(
            onpointercancel,
            PointerEvent,
            "pointercancel",
            log,
            phase,
            revision,
            owner
        ),
        observed!(
            ongotpointercapture,
            PointerEvent,
            "gotpointercapture",
            log,
            phase,
            revision,
            owner
        ),
        observed!(
            onlostpointercapture,
            PointerEvent,
            "lostpointercapture",
            log,
            phase,
            revision,
            owner
        ),
        observed!(
            ontouchstart,
            TouchEvent,
            "touchstart",
            log,
            phase,
            revision,
            owner
        ),
        observed!(
            ontouchmove,
            TouchEvent,
            "touchmove",
            log,
            phase,
            revision,
            owner
        ),
        observed!(
            ontouchend, TouchEvent, "touchend", log, phase, revision, owner
        ),
        observed!(
            ontouchcancel,
            TouchEvent,
            "touchcancel",
            log,
            phase,
            revision,
            owner
        ),
    ]
}

#[component]
fn NestedProbe(log: Signal<Vec<String>>) -> Element {
    let mut is_open = use_signal(|| false);
    let should_cancel = use_signal(|| false);
    let owner = current_scope_id();
    rsx! {
        button { id: "dialog-boundary-open-nested", onclick: move |_| is_open.set(true), "Open nested" }
        Dialog { is_open: is_open(), on_open_change: move |next| is_open.set(next), label: "Nested boundary",
            attributes: attributes(log, Phase::NestedRoot, 0, owner, should_cancel),
            button { id: "dialog-boundary-nested-action", ..attributes(log, Phase::NestedChild, 0, owner, should_cancel), "Nested action" }
        }
    }
}

#[component]
fn App() -> Element {
    let mut log = use_signal(Vec::<String>::new);
    let mut mode = use_signal(|| Mode::Modal);
    let mut is_open = use_signal(|| true);
    let mut should_cancel = use_signal(|| false);
    let mut should_refuse = use_signal(|| true);
    let mut revision = use_signal(|| 0);
    let mut close_requests = use_signal(|| 0);
    let mut purpose = use_signal(|| DialogPurpose::Info);
    let owner = current_scope_id();
    rsx! {
        document::Style { {STYLES} }
        main {
            h1 { "Dialog caller press boundary" }
            button { id: "dialog-boundary-clear", onclick: move |_| log.write().clear(), "Clear log" }
            button { id: "dialog-boundary-revision", onclick: move |_| revision += 1, "Replace callbacks" }
            button { id: "dialog-boundary-cancel", onclick: move |_| should_cancel.toggle(), "Toggle cancellation" }
            button { id: "dialog-boundary-refuse", onclick: move |_| should_refuse.toggle(), "Toggle refusal" }
            button { id: "dialog-boundary-reopen", onclick: move |_| is_open.set(true), "Reopen" }
            select { id: "dialog-boundary-mode", onchange: move |event| {
                mode.set(if event.value() == "inline" { Mode::Inline } else { Mode::Modal });
                is_open.set(true);
            },
                option { value: "modal", "Modal" }
                option { value: "inline", "Inline" }
            }
            select { id: "dialog-boundary-purpose", onchange: move |event| purpose.set(match event.value().as_str() {
                "form" => DialogPurpose::Form,
                "required" => DialogPurpose::Required,
                _ => DialogPurpose::Info,
            }),
                option { value: "info", "Info" }
                option { value: "form", "Form" }
                option { value: "required", "Required" }
            }
            // Keep diagnostic growth out of layout while a trusted press is in flight.
            output { id: "dialog-boundary-log", hidden: true, "{log():?}" }
            output { id: "dialog-boundary-close-requests", "{close_requests()}" }
            output { id: "dialog-boundary-revision-value", "{revision()}" }
            Dialog { is_inline: true, is_open: true, on_open_change: |_| {}, label: "Inert callback value",
                attributes: vec![Attribute::new("onclick", "window.invalidDialogCallbackRan=true", None, false)],
                "data-invalid-dialog-value": "",
                button { id: "dialog-boundary-invalid-action", "Inert value action" }
            }
            div { id: "dialog-boundary-ancestor", ..attributes(log, Phase::Ancestor, revision(), owner, should_cancel),
                Dialog { is_open: is_open(), is_inline: mode() == Mode::Inline, purpose: purpose(), label: "Caller boundary",
                    on_open_change: move |next| {
                        close_requests += 1;
                        if !should_refuse() { is_open.set(next); }
                    },
                    attributes: attributes(log, Phase::Root, revision(), owner, should_cancel),
                    "data-boundary-dialog": "",
                    button { id: "dialog-boundary-action", ..attributes(log, Phase::Child, revision(), owner, should_cancel), "Inner action" }
                    a { id: "dialog-boundary-link", href: "#dialog-boundary-navigation", "Native link" }
                    NestedProbe { log }
                }
                button { id: "dialog-boundary-outside", "Outside positive control" }
            }
        }
    }
}
