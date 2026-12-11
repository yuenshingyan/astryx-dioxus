use std::cell::RefCell;
use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use astryx_dioxus::{
    ComplexSelector, ComplexSelectorContent, ComplexSelectorHandle, ComplexSelectorRenderState,
    ComplexSelectorStartIcon, ComplexSelectorTriggerProps, ComplexSelectorVariant, ElementSize,
    FieldStatusInput, FieldStatusPlacement, IconEntry, IconRequest, InputStatusType,
    LayerPlacement, PopoverAlignment,
};
use dioxus::prelude::*;

fn mount<F: Fn() -> Element + Clone + 'static>(app: F) -> VirtualDom {
    // Construct callbacks only while the root is running inside Dioxus.
    let mut dom = VirtualDom::new_with_props(|app: F| app(), app);
    dom.rebuild_in_place();
    dom.render_immediate_to_vec();
    dom
}

fn render<F: Fn() -> Element + Clone + 'static>(app: F) -> String {
    dioxus_ssr::render(&mount(app))
}

fn attributes<'a>(html: &'a str, marker: &str) -> &'a str {
    html.split('<')
        .filter_map(|element| element.split_once('>').map(|(attrs, _)| attrs))
        .find(|attrs| attrs.contains(marker))
        .expect("expected rendered element")
}

#[test]
fn every_variant_accepts_every_size_without_changing_dialog_semantics() {
    for (variant, variant_name) in [
        (ComplexSelectorVariant::Input, "input"),
        (ComplexSelectorVariant::Secondary, "secondary"),
        (ComplexSelectorVariant::Ghost, "ghost"),
    ] {
        for (size, size_name) in [
            (ElementSize::Small, "sm"),
            (ElementSize::Medium, "md"),
            (ElementSize::Large, "lg"),
        ] {
            let html = render(move || {
                rsx! {
                    ComplexSelector { label: "Choice", value: (), on_change: move |_| {}, variant, size }
                }
            });
            let control = attributes(&html, "class=\"astryx-complex-selector__control");
            assert!(control.contains(&format!("data-variant=\"{variant_name}\"")));
            assert!(control.contains(&format!("data-size=\"{size_name}\"")));
            let trigger = attributes(&html, "role=\"combobox\"");
            assert!(trigger.contains("aria-haspopup=\"dialog\""));
            assert!(trigger.contains("aria-expanded=\"false\""));
            assert!(trigger.contains("aria-label=\"Choice\""));
        }
    }
}

#[test]
fn trigger_height_and_resting_paint_use_the_declared_shared_tokens() {
    // This checks stylesheet wiring, not rendered pixels or pinned visual parity.
    let css = include_str!("../assets/styles/components/complex-selector.css");
    let tokens = include_str!("../assets/styles/theme/tokens.css");
    for (size, height) in [("sm", 28), ("md", 32), ("lg", 36)] {
        assert!(tokens.contains(&format!("--size-element-{size}: {height}px;")));
        assert!(css.contains(&format!("--_selector-height: var(--size-element-{size});")));
    }
    assert!(css.contains("block-size: var(--_selector-height);"));
    assert!(css.contains("border: var(--border-width) solid var(--color-border-emphasized);"));
    assert!(css.contains(
        "[data-variant=\"secondary\"] { border: 0; background-color: var(--color-neutral);"
    ));
    assert!(css.contains("[data-variant=\"ghost\"] { border: 0; background-color: transparent;"));
}

#[test]
fn every_placement_alignment_pair_reaches_the_owned_popup() {
    for (placement, placement_name) in [
        (LayerPlacement::Above, "above"),
        (LayerPlacement::Below, "below"),
        (LayerPlacement::Start, "start"),
        (LayerPlacement::End, "end"),
    ] {
        for (alignment, alignment_name) in [
            (PopoverAlignment::Start, "start"),
            (PopoverAlignment::Center, "center"),
            (PopoverAlignment::End, "end"),
        ] {
            let html = render(move || {
                rsx! {
                    ComplexSelector { label: "Choice", value: (), on_change: move |_| {}, placement, alignment }
                }
            });
            let popup = attributes(&html, "role=\"dialog\"");
            assert!(popup.contains(&format!("data-placement=\"{placement_name}\"")));
            assert!(popup.contains(&format!("data-alignment=\"{alignment_name}\"")));
            assert!(popup.contains("data-popover-trigger-mode=\"explicit\""));
            assert!(popup.contains("data-popover-anchor=\""));
        }
    }
}

#[test]
fn status_matrix_resolves_attached_and_preserves_severity_and_descriptions() {
    for variant in [
        ComplexSelectorVariant::Input,
        ComplexSelectorVariant::Secondary,
        ComplexSelectorVariant::Ghost,
    ] {
        for (severity, severity_name, accessible_name) in [
            (InputStatusType::Warning, "warning", "Warning"),
            (InputStatusType::Error, "error", "Error"),
            (InputStatusType::Success, "success", "Success"),
        ] {
            for (status_variant, has_status_tooltip) in [
                (FieldStatusPlacement::Attached, false),
                (FieldStatusPlacement::Detached, false),
                (FieldStatusPlacement::Attached, true),
            ] {
                let html = render(move || {
                    rsx! {
                        ComplexSelector { label: "Choice", value: (), on_change: move |_| {},
                            variant, status_variant, has_status_tooltip,
                            status: FieldStatusInput { status_type: severity,
                                message: Some("Validation detail".into()), message_id: None },
                        }
                    }
                });
                let trigger = attributes(&html, "role=\"combobox\"");
                assert_eq!(
                    trigger.contains("aria-invalid=\"true\""),
                    severity == InputStatusType::Error
                );
                let control = attributes(&html, "class=\"astryx-complex-selector__control");
                assert!(control.contains(&format!("data-status=\"{severity_name}\"")));
                let (_, description) = trigger
                    .split_once("aria-describedby=\"")
                    .expect("status description");
                let (id, _) = description.split_once('"').expect("description ID");
                assert!(html.contains(&format!("id=\"{id}\"")));
                assert!(html.contains("Validation detail"));
                if has_status_tooltip {
                    assert!(!html.contains(" data-astryx-field-status="));
                    assert!(html.contains("role=\"tooltip\""));
                    let tip = attributes(&html, "class=\"astryx-complex-selector__status-tip\"");
                    assert!(tip.contains("type=\"button\""));
                    assert!(tip.contains(&format!("aria-label=\"{accessible_name}\"")));
                    assert!(!html.contains("class=\"astryx-complex-selector__indicator\""));
                } else {
                    let is_attached = variant == ComplexSelectorVariant::Input
                        && status_variant == FieldStatusPlacement::Attached;
                    let status = attributes(&html, "data-astryx-field-status=");
                    let resolved = if is_attached { "attached" } else { "detached" };
                    assert!(status.contains(&format!("data-variant=\"{resolved}\"")));
                    let indicator =
                        attributes(&html, "class=\"astryx-complex-selector__indicator\"");
                    assert_eq!(indicator.contains("data-status="), is_attached);
                    assert!(!html.contains("class=\"astryx-complex-selector__status-tip\""));
                }
            }
        }
    }
}

#[test]
fn omitted_status_placement_defaults_to_attached_only_for_input() {
    for (variant, resolved) in [
        (ComplexSelectorVariant::Input, "attached"),
        (ComplexSelectorVariant::Secondary, "detached"),
        (ComplexSelectorVariant::Ghost, "detached"),
    ] {
        let html = render(move || {
            rsx! {
                ComplexSelector { label: "Choice", value: (), on_change: move |_| {}, variant,
                    status: FieldStatusInput { status_type: InputStatusType::Warning,
                        message: Some("Validation detail".into()), message_id: None },
                }
            }
        });
        let status = attributes(&html, "data-astryx-field-status=");
        assert!(status.contains(&format!("data-variant=\"{resolved}\"")));
    }
}

#[test]
fn explicit_loading_and_disablement_are_independent_render_inputs() {
    for is_loading in [false, true] {
        for is_disabled in [false, true] {
            let html = render(move || {
                rsx! {
                    ComplexSelector { label: "Choice", value: 42, on_change: move |_| {},
                        is_loading, is_disabled,
                        render_content: move |(bindings, state): (ComplexSelectorContent<i32>, ComplexSelectorRenderState)| {
                            assert_eq!(bindings.value, 42);
                            assert_eq!(state.is_busy, is_loading);
                            assert!(!state.is_open && !bindings.is_open);
                            rsx! { p { "Caller-owned content" } }
                        },
                    }
                }
            });
            let trigger = attributes(&html, "role=\"combobox\"");
            assert_eq!(trigger.contains("aria-busy=\"true\""), is_loading);
            assert_eq!(trigger.contains("aria-disabled=\"true\""), is_disabled);
            assert_eq!(html.contains("astryx-spinner"), is_loading);
            assert!(
                !trigger
                    .split_whitespace()
                    .any(|attr| attr == "disabled" || attr.starts_with("disabled="))
            );
        }
    }
}

#[test]
fn handle_queries_live_state_and_notifies_only_visibility_transitions() {
    let handle = Rc::new(RefCell::new(None::<ComplexSelectorHandle>));
    let content = Rc::new(RefCell::new(None::<ComplexSelectorContent<i32>>));
    let notifications = Rc::new(RefCell::new(Vec::new()));
    let mut dom = mount({
        let handle = handle.clone();
        let content = content.clone();
        let notifications = notifications.clone();
        move || {
            let handle = handle.clone();
            let content = content.clone();
            let notifications = notifications.clone();
            rsx! {
                ComplexSelector { label: "Choice", value: 42, on_change: move |_| {},
                    handle_ref: move |next| *handle.borrow_mut() = Some(next),
                    on_open_change: move |next| notifications.borrow_mut().push(next),
                    render_content: move |(bindings, state): (ComplexSelectorContent<i32>, ComplexSelectorRenderState)| {
                        assert_eq!(bindings.is_open, state.is_open);
                        *content.borrow_mut() = Some(bindings);
                        rsx! { p { "Caller-owned content" } }
                    },
                }
            }
        }
    });
    let handle = handle.borrow().expect("mounted selector handle");
    assert!(!handle.is_open());
    dom.in_runtime(|| {
        handle.open();
        assert!(
            handle.is_open(),
            "query must see the request before a render"
        );
        handle.open();
    });
    dom.render_immediate_to_vec();
    assert!(
        attributes(&dioxus_ssr::render(&dom), "role=\"combobox\"")
            .contains("aria-expanded=\"true\"")
    );
    let close = content.borrow().as_ref().expect("content bindings").close;
    dom.in_runtime(|| {
        close.call(());
        assert!(!handle.is_open());
        handle.close();
        handle.toggle();
        assert!(handle.is_open());
        handle.toggle();
        assert!(!handle.is_open());
    });
    dom.render_immediate_to_vec();
    assert_eq!(*notifications.borrow(), [true, false, true, false]);
    assert!(
        attributes(&dioxus_ssr::render(&dom), "role=\"combobox\"")
            .contains("aria-expanded=\"false\"")
    );
}

#[test]
fn commit_helper_notifies_without_overwriting_caller_controlled_value() {
    let content = Rc::new(RefCell::new(None::<ComplexSelectorContent<i32>>));
    let commits = Rc::new(RefCell::new(Vec::new()));
    let mut dom = mount({
        let content = content.clone();
        let commits = commits.clone();
        move || {
            let content = content.clone();
            let commits = commits.clone();
            rsx! {
                ComplexSelector { label: "Choice", value: 42,
                    on_change: move |next| commits.borrow_mut().push(next),
                    content: move |bindings: ComplexSelectorContent<i32>| {
                        *content.borrow_mut() = Some(bindings.clone());
                        rsx! { p { "Controlled {bindings.value}" } }
                    },
                }
            }
        }
    });
    let change = content
        .borrow()
        .as_ref()
        .expect("content bindings")
        .on_change;
    dom.in_runtime(|| change.call(99));
    dom.render_immediate_to_vec();
    assert_eq!(*commits.borrow(), [99]);
    assert!(dioxus_ssr::render(&dom).contains("Controlled 42"));
}

#[test]
fn disabled_commit_helper_does_not_notify_or_start_an_action() {
    let content = Rc::new(RefCell::new(None::<ComplexSelectorContent<i32>>));
    let dom = mount({
        let content = content.clone();
        move || {
            let content = content.clone();
            rsx! {
                ComplexSelector { label: "Locked choice", value: 42, is_disabled: true,
                    on_change: move |_| -> () { panic!("disabled commit must not notify") },
                    change_action: move |_| -> Pin<Box<dyn Future<Output = ()>>> {
                        panic!("disabled commit must not start async work")
                    },
                    content: move |bindings: ComplexSelectorContent<i32>| {
                        *content.borrow_mut() = Some(bindings);
                        VNode::empty()
                    },
                }
            }
        }
    });
    let change = content
        .borrow()
        .as_ref()
        .expect("content bindings")
        .on_change;
    dom.in_runtime(|| change.call(99));
    assert!(dioxus_ssr::render(&dom).contains("aria-disabled=\"true\""));
}

#[test]
fn custom_glyph_bindings_target_the_same_anchor_dialog_and_focus_return_element() {
    let html = render(|| {
        rsx! {
            ComplexSelector { label: "Folder action", value: (), on_change: move |_| {},
                is_loading: true, container_class: "unused-field", control_class: "unused-control",
                trigger_label: rsx! { "Unused built-in value" },
                render_trigger: |bindings: ComplexSelectorTriggerProps| {
                    let attrs = bindings.attributes();
                    rsx! { button { r#type: "button", class: "caller-glyph",
                        onclick: bindings.onclick, onkeydown: bindings.onkeydown,
                        onmounted: bindings.onmounted, ..attrs,
                        svg { "aria-hidden": "true", "data-caller-artwork": "true" }
                    } }
                },
            }
        }
    });
    let trigger = attributes(&html, "class=\"caller-glyph\"");
    let popup = attributes(&html, "role=\"dialog\"");
    let id = trigger
        .split_once("id=\"")
        .expect("trigger ID")
        .1
        .split_once('"')
        .expect("complete ID")
        .0;
    let controls = trigger
        .split_once("aria-controls=\"")
        .expect("controlled dialog")
        .1
        .split_once('"')
        .expect("complete dialog ID")
        .0;
    for expected in [
        "role=\"combobox\"",
        "aria-label=\"Folder action\"",
        "aria-haspopup=\"dialog\"",
        "aria-expanded=\"false\"",
        "aria-busy=\"true\"",
    ] {
        assert!(trigger.contains(expected), "{expected}: {trigger}");
    }
    assert!(popup.contains(&format!("id=\"{controls}\"")));
    assert!(popup.contains(&format!("data-popover-anchor=\"{id}\"")));
    assert!(popup.contains(&format!("data-popover-focus-return=\"{id}\"")));
    assert!(popup.contains("data-popover-restore-always=\"true\""));
    assert!(popup.contains("aria-label=\"Folder action\""));
    assert!(html.contains("data-caller-artwork=\"true\""));
    for absent in [
        "<label",
        "unused-field",
        "unused-control",
        "Unused built-in value",
        "astryx-complex-selector__control",
        "astryx-complex-selector__indicator",
        "astryx-spinner",
    ] {
        assert!(
            !html.contains(absent),
            "custom trigger must replace {absent}"
        );
    }
}

#[test]
fn disabled_reason_describes_only_disabled_focusable_triggers_in_both_render_paths() {
    for has_custom_trigger in [false, true] {
        for is_disabled in [false, true] {
            for reason in ["Permission required", "   "] {
                let html = render(move || {
                    let render_trigger = has_custom_trigger.then(|| Callback::new(|bindings: ComplexSelectorTriggerProps| {
                        let attrs = bindings.attributes();
                        rsx! { button { r#type: "button", onclick: bindings.onclick,
                            onkeydown: bindings.onkeydown, onmounted: bindings.onmounted, ..attrs, "◇" } }
                    }));
                    rsx! {
                        ComplexSelector { label: "Locked choice", value: (), on_change: move |_| {},
                            is_disabled, disabled_message: reason, render_trigger,
                        }
                    }
                });
                let trigger = attributes(&html, "role=\"combobox\"");
                assert_eq!(trigger.contains("aria-disabled=\"true\""), is_disabled);
                assert!(
                    !trigger
                        .split_whitespace()
                        .any(|attr| attr == "disabled" || attr.starts_with("disabled="))
                );
                assert!(!trigger.contains("tabindex=\"-1\""));
                let has_reason = is_disabled && !reason.trim().is_empty();
                assert_eq!(trigger.contains("aria-describedby="), has_reason);
                assert_eq!(html.contains("role=\"tooltip\""), has_reason);
                if has_reason {
                    let description = trigger
                        .split_once("aria-describedby=\"")
                        .expect("reason ID")
                        .1
                        .split_once('"')
                        .expect("complete reason ID")
                        .0;
                    let tooltip = attributes(&html, "role=\"tooltip\"");
                    assert!(tooltip.contains(&format!("id=\"{description}\"")));
                    assert!(html.contains("Permission required"));
                }
            }
        }
    }
}

fn semantic_start_glyph(_: IconRequest) -> Element {
    rsx! { svg { "data-closure-semantic-glyph": "true" } }
}

#[test]
fn semantic_start_icon_uses_the_registry_and_label_targets_the_actual_trigger() {
    let factory: fn(IconRequest) -> Element = semantic_start_glyph;
    IconEntry::register_factories([("complex-selector-closure:leading".into(), factory)])
        .expect("valid unique icon registration");
    let html = render(|| {
        rsx! {
            ComplexSelector { label: "Choose destination", value: (), on_change: move |_| {},
                placeholder: "Pick a folder",
                start_icon: ComplexSelectorStartIcon::Name("complex-selector-closure:leading".into()),
            }
        }
    });
    let trigger = attributes(&html, "role=\"combobox\"");
    let id = trigger
        .split_once("id=\"")
        .expect("trigger ID")
        .1
        .split_once('"')
        .expect("complete trigger ID")
        .0;
    assert!(html.contains(&format!("for=\"{id}\"")));
    assert!(trigger.contains("aria-label=\"Choose destination\""));
    assert!(html.contains("data-closure-semantic-glyph=\"true\""));
    assert!(html.contains("data-placeholder=\"true\""));
    assert!(html.contains("Pick a folder"));
    assert!(!html.contains("Select..."));
}
