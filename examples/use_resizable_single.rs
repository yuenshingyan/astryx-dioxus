//! Configured single regions: synchronous storage and caller-owned collapse.
use dioxus::prelude::*;

use astryx_dioxus::{
    ResizableOptions, ResizableRegion, ResizeCollapseControl, ResizeHandleWithOptions, STYLES,
    UseResizableSingleConfig, percent, pixel, use_resizable_single,
};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut is_blocked_mounted = use_signal(|| false);
    let mut has_stored_owner = use_signal(|| true);
    rsx! {
        style { "{STYLES}" }
        main {
            button { id: "remove-stored-owner", onclick: move |_| has_stored_owner.set(false), "Remove stored owner" }
            if has_stored_owner() { StoredRegion {} }
            ControlledRegion {} PendingRegion {}
            for name in ["legacy", "zero", "bad", "collapsed-only", "negative"] {
                MatrixRegion { key: "{name}", name }
            }
            button { id: "mount-blocked", onclick: move |_| is_blocked_mounted.set(true), "Mount with unavailable storage" }
            if is_blocked_mounted() { MatrixRegion { name: "blocked" } }
        }
    }
}

#[component]
fn StoredRegion() -> Element {
    let mut events = use_signal(Vec::<String>::new);
    let mut slot = use_signal(|| None::<ResizableRegion>);
    let mut has_second_key = use_signal(|| false);
    let mut has_handle = use_signal(|| true);
    let size_callback = use_callback(move |size: f64| {
        let seen = slot.peek().as_ref().map_or(-1.0, |region| region.size());
        events.with_mut(|events| events.push(format!("s:{size}@{seen}")));
    });
    let collapse_callback = use_callback(move |is_collapsed: bool| {
        let seen = slot.peek().as_ref().map_or(-1.0, |region| region.size());
        events.with_mut(|events| events.push(format!("c:{is_collapsed}@{seen}")));
    });
    let key = if has_second_key() {
        "single-next"
    } else {
        "single-stored"
    };
    let region = use_resizable_single(
        UseResizableSingleConfig::new(ResizableOptions {
            collapsible: true,
            ..ResizableOptions::default()
        })
        .with_auto_save_id(key)
        .with_on_size_change(size_callback)
        .with_on_collapse_change(collapse_callback),
    );
    use_effect(move || slot.set(Some(region)));
    let size = region.size();
    let trace = events.read().join("|");
    rsx! {
        output { id: "stored-value", "{size}" }
        output { id: "stored-ready", "{slot().is_some()}" }
        output { id: "stored-events", "{trace}" }
        button { id: "stored-expand", onclick: move |_| region.expand(), "Expand stored" }
        button { id: "stored-collapse", onclick: move |_| region.collapse(), "Collapse stored" }
        button { id: "stored-resize", onclick: move |_| region.resize(360.0), "Resize stored" }
        button { id: "stored-invalid", onclick: move |_| { region.resize(f64::NAN); region.resize(-1.0); }, "Ignore invalid requests" }
        button { id: "stored-switch-key", onclick: move |_| has_second_key.set(true), "Change storage key" }
        button { id: "remove-handle", onclick: move |_| has_handle.set(false), "Remove handle" }
        button { id: "restore-handle", onclick: move |_| has_handle.set(true), "Restore handle" }
        div { style: "display:flex;height:120px;width:700px",
            div { id: "stored-pane", style: "width:{size}px;flex:none;height:120px", "Stored pane" }
            if has_handle() { ResizeHandleWithOptions { resizable: region, controls: "stored-pane", label: "Stored region" } }
        }
    }
}

#[component]
fn ControlledRegion() -> Element {
    let mut is_owner_collapsed = use_signal(|| false);
    let mut has_new_callback = use_signal(|| false);
    let mut events = use_signal(Vec::<String>::new);
    let mut slot = use_signal(|| None::<ResizableRegion>);
    let old_callback = use_callback(move |size: f64| {
        let seen = slot.peek().as_ref().map_or(-1.0, |region| region.size());
        events.with_mut(|events| events.push(format!("old:{size}@{seen}")));
    });
    let new_callback = use_callback(move |size: f64| {
        let seen = slot.peek().as_ref().map_or(-1.0, |region| region.size());
        events.with_mut(|events| events.push(format!("new:{size}@{seen}")));
    });
    let collapse_callback = use_callback(move |is_collapsed: bool| {
        let seen = slot.peek().as_ref().map_or(-1.0, |region| region.size());
        events.with_mut(|events| events.push(format!("c:{is_collapsed}@{seen}")));
    });
    let region = use_resizable_single(
        UseResizableSingleConfig::new(ResizableOptions {
            collapsible: true,
            ..ResizableOptions::default()
        })
        .with_auto_save_id("single-controlled")
        .with_collapse_control(ResizeCollapseControl::controlled(is_owner_collapsed()))
        .with_on_size_change(if has_new_callback() {
            new_callback
        } else {
            old_callback
        })
        .with_on_collapse_change(collapse_callback),
    );
    use_effect(move || slot.set(Some(region)));
    let size = region.size();
    let trace = events.read().join("|");
    rsx! {
        output { id: "controlled-value", "{size}" }
        output { id: "controlled-ready", "{slot().is_some()}" }
        output { id: "controlled-events", "{trace}" }
        output { id: "callback-version", "{has_new_callback()}" }
        button { id: "controlled-close-request", onclick: move |_| region.collapse(), "Request close" }
        button { id: "controlled-open-request", onclick: move |_| region.expand(), "Request open" }
        button { id: "owner-closes", onclick: move |_| is_owner_collapsed.set(true), "Owner closes" }
        button { id: "owner-opens", onclick: move |_| is_owner_collapsed.set(false), "Owner opens" }
        button { id: "controlled-resize", onclick: move |_| region.resize(360.0), "Resize controlled" }
        button { id: "new-callback", onclick: move |_| has_new_callback.set(true), "Replace size callback" }
        div { style: "display:flex;height:120px;width:700px",
            div { id: "controlled-pane", style: "width:{size}px;flex:none;height:120px", "Controlled pane" }
            ResizeHandleWithOptions { resizable: region, controls: "controlled-pane", label: "Controlled region" }
        }
    }
}

#[component]
fn PendingRegion() -> Element {
    let mut is_attached = use_signal(|| false);
    let mut events = use_signal(Vec::<String>::new);
    let callback =
        use_callback(move |size: f64| events.with_mut(|events| events.push(size.to_string())));
    let region = use_resizable_single(
        UseResizableSingleConfig::new(ResizableOptions {
            default_size: percent(50.0, None),
            min_size: pixel(0.0),
            basis_id: Some("single-late-basis".into()),
            ..ResizableOptions::default()
        })
        .with_auto_save_id("single-pending")
        .with_on_size_change(callback),
    );
    let size = region.size();
    let trace = events.read().join("|");
    rsx! {
        if is_attached() { div { id: "single-late-basis", style: "width:333px;height:20px", "Late basis" } }
        output { id: "pending-value", "{size}" }
        output { id: "pending-events", "{trace}" }
        button { id: "pending-select", onclick: move |_| region.resize(93.0), "Select before measurement" }
        button { id: "pending-attach", onclick: move |_| is_attached.set(true), "Attach basis" }
    }
}

#[component]
fn MatrixRegion(name: &'static str) -> Element {
    let region = use_resizable_single(
        UseResizableSingleConfig::new(ResizableOptions {
            collapsible: true,
            ..ResizableOptions::default()
        })
        .with_auto_save_id(format!("single-{name}")),
    );
    let size = region.size();
    let is_collapsed = region.is_collapsed();
    rsx! { output { id: "matrix-{name}", "{size}:{is_collapsed}" } }
}
