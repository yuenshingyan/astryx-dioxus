use dioxus::prelude::*;

use astryx_dioxus::{
    Dialog, DialogPurpose, LayerDepthProvider, STYLES, UseFocusTrapOptions, use_focus_trap,
};

fn main() {
    dioxus::launch(App);
}

#[component]
fn TrapProbe(on_dismiss: EventHandler<()>) -> Element {
    let trap = use_focus_trap(UseFocusTrapOptions {
        is_active: true,
        on_escape: Some(on_dismiss),
    });
    rsx! {
        div {
            id: "dismissal-trap",
            onmounted: move |event| {
                trap.container_ref.call(event);
                trap.focus_first();
            },
            button { id: "dismissal-trap-focus", "Trap focus" }
        }
    }
}

#[component]
fn App() -> Element {
    let mut is_owner_mounted = use_signal(|| true);
    let mut is_open = use_signal(|| false);
    let mut is_required = use_signal(|| true);
    let mut is_trap_open = use_signal(|| false);
    let mut is_refusing = use_signal(|| false);
    let mut has_new_callback = use_signal(|| false);
    let mut parent_requests = use_signal(|| 0);
    let mut old_requests = use_signal(|| 0);
    let mut new_requests = use_signal(|| 0);
    let mut is_pair_open = use_signal(|| false);
    let mut is_pair_child_open = use_signal(|| false);
    let should_use_new_callback = has_new_callback();
    rsx! {
        document::Style { {STYLES} }
        main {
            h1 { "Shared layer dismissal boundary" }
            output { id: "dismissal-counts", "{parent_requests()}:{old_requests()}:{new_requests()}" }
            button { id: "dismissal-open", onclick: move |_| { is_owner_mounted.set(true); is_open.set(true); }, "Open" }
            button { id: "dismissal-pair", onclick: move |_| { is_pair_open.set(true); is_pair_child_open.set(true); }, "Open pair together" }
            if is_owner_mounted() {
                Dialog {
                    is_open: is_open(),
                    purpose: if is_required() { DialogPurpose::Required } else { DialogPurpose::Info },
                    label: "Dismissal parent",
                    on_open_change: move |next| {
                        parent_requests += 1;
                        if !is_refusing() { is_open.set(next); }
                    },
                    button { id: "dismissal-trap-open", onclick: move |_| is_trap_open.set(true), "Open trap" }
                    button { id: "dismissal-refuse", onclick: move |_| is_refusing.toggle(), "Toggle refusal" }
                    button { id: "dismissal-callback", onclick: move |_| has_new_callback.toggle(), "Replace callback" }
                    button { id: "dismissal-purpose", onclick: move |_| is_required.toggle(), "Toggle purpose" }
                    button { id: "dismissal-unmount", onclick: move |_| { is_owner_mounted.set(false); is_open.set(false); is_trap_open.set(false); }, "Remove owner" }
                    if is_open() && is_trap_open() {
                        TrapProbe { on_dismiss: move |_| {
                            if should_use_new_callback { new_requests += 1; } else { old_requests += 1; }
                            if !is_refusing() { is_trap_open.set(false); }
                        } }
                    }
                }
            }
            // Both layers mount/open in one render. Their logical nesting must
            // win even if child effects or browser show order run first.
            Dialog { is_open: is_pair_open(), label: "Pair parent", on_open_change: move |next| is_pair_open.set(next),
                button { "Pair parent focus" }
                Dialog { is_open: is_pair_child_open(), label: "Pair child", on_open_change: move |next| is_pair_child_open.set(next),
                    button { "Pair child focus" }
                }
            }
            Dialog { is_inline: true, is_open: true, label: "Inline non-layer", on_open_change: move |_| parent_requests += 100,
                LayerDepthProvider { button { id: "dismissal-inline", "Inline focus" } }
            }
        }
    }
}
