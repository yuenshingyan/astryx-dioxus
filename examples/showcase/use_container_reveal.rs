use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;

use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, Card, ContainerRevealOptions, ContainerRevealState,
    ContentRevealOptions, ContentRevealVisibility, Icon, IconSize, Item, SpacingStep, Stack, Text,
    TextColor, TextType, Thumbnail, UseContainerRevealOptions, use_container_reveal,
};

enum FileAction {
    Edit,
    Delete,
}

// Actual React-package paths used by the pinned template, not registry aliases.
fn action_icon(action: FileAction) -> Element {
    let path = match action {
        FileAction::Edit => {
            "m16.862 4.487 1.687-1.688a1.875 1.875 0 1 1 2.652 2.652L6.832 19.82a4.5 4.5 0 0 1-1.897 1.13l-2.685.8.8-2.685a4.5 4.5 0 0 1 1.13-1.897L16.863 4.487Zm0 0L19.5 7.125"
        }
        FileAction::Delete => {
            "m14.74 9-.346 9m-4.788 0L9.26 9m9.968-3.21c.342.052.682.107 1.022.166m-1.022-.165L18.16 19.673a2.25 2.25 0 0 1-2.244 2.077H8.084a2.25 2.25 0 0 1-2.244-2.077L4.772 5.79m14.456 0a48.108 48.108 0 0 0-3.478-.397m-12 .562c.34-.059.68-.114 1.022-.165m0 0a48.11 48.11 0 0 1 3.478-.397m7.5 0v-.916c0-1.18-.91-2.164-2.09-2.201a51.964 51.964 0 0 0-3.32 0c-1.18.037-2.09 1.022-2.09 2.201v.916m7.5 0a48.667 48.667 0 0 0-7.5 0"
        }
    };
    rsx! { Icon { size: IconSize::Small, icon: rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", "aria-hidden": "true",
            path { d: path, stroke_linecap: "round", stroke_linejoin: "round" }
        }
    } } }
}

#[component]
fn FileRow(name: &'static str, on_action: EventHandler<String>) -> Element {
    let reveal = use_container_reveal(UseContainerRevealOptions::default());
    let container = reveal.get_container_props(ContainerRevealOptions::default());
    let content = reveal.get_content_reveal_props(ContentRevealOptions::default());
    rsx! {
        Item { label: name, description: Some("Edited 2 hours ago".into()),
            class: container.class.unwrap_or_default(), style: container.style.unwrap_or_default(),
            "data-reveal-file": name,
            end_content: rsx! {
                span { class: content.class, style: "display:flex;gap:4px",
                    Button { label: "Edit {name}", variant: ButtonVariant::Ghost, is_icon_only: true,
                        icon: action_icon(FileAction::Edit),
                        onclick: move |_| on_action.call(format!("Edit {name}")),
                    }
                    Button { label: "Delete {name}", variant: ButtonVariant::Ghost, is_icon_only: true,
                        icon: action_icon(FileAction::Delete),
                        onclick: move |_| on_action.call(format!("Delete {name}")),
                    }
                }
            },
        }
    }
}

#[component]
fn NamedTemplate() -> Element {
    let mut action = use_signal(String::new);
    rsx! {
        section { id: "container-reveal-template",
            h3 { "useContainerReveal — Reveal-on-hover Row Actions" }
            Card { style: "width:420px;padding:8px",
                Stack { gap: SpacingStep::Zero,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY,
                        style: "padding-inline:12px;padding-bottom:8px",
                        "Hover a row — or Tab into it — to reveal its actions. Under a coarse primary pointer (a phone or tablet) they stay visible."
                    }
                    for name in ["report.pdf", "budget.xlsx", "notes.txt"] {
                        FileRow { key: "{name}", name, on_action: move |value| action.set(value) }
                    }
                }
            }
            output { id: "container-reveal-action", "{action}" }
        }
    }
}

#[component]
fn Probe(
    id: &'static str,
    #[props(default)] container_options: ContainerRevealOptions,
    #[props(default)] content_options: ContentRevealOptions,
    #[props(default = true)] is_enabled: bool,
) -> Element {
    // Caller-only instrumentation: the hook itself allocates no render state.
    let renders = use_hook(|| Rc::new(Cell::new(0_usize)));
    renders.set(renders.get() + 1);
    let reveal = use_container_reveal(UseContainerRevealOptions { is_enabled });
    let container = reveal.get_container_props(container_options);
    let content = reveal.get_content_reveal_props(content_options);
    rsx! {
        div { id, class: container.class,
            style: container.style,
            "data-reveal-probe": "true", "data-render-count": renders.get(),
            span { style: "display:inline-block;min-width:120px;height:24px", "{id}" }
            span { id: "{id}-content", class: content.class,
                style: "display:inline-flex;width:110px;height:28px;align-items:center;justify-content:center",
                button { id: "{id}-action", r#type: "button", "aria-label": "Action {id}", "Action" }
            }
        }
    }
}

#[component]
fn Diagnostics() -> Element {
    let mut is_enabled = use_signal(|| true);
    let mut should_mount = use_signal(|| true);
    let mut state = use_signal(|| None::<ContainerRevealState>);
    let mut visibility = use_signal(|| None::<ContentRevealVisibility>);
    let mut delay = use_signal(|| Duration::from_millis(180));
    rsx! {
        section { id: "container-reveal-diagnostics", "data-delay-ms": delay().as_millis().to_string(), "data-enabled": is_enabled().to_string(), "data-state": format!("{:?}", state()), "data-visibility": format!("{:?}", visibility()),
            button { id: "reveal-toggle-enabled", onclick: move |_| is_enabled.toggle(), "Toggle enabled" }
            button { id: "reveal-toggle-mount", onclick: move |_| should_mount.toggle(), "Toggle mount" }
            button { id: "reveal-state-natural", onclick: move |_| state.set(None), "Natural" }
            button { id: "reveal-state-active", onclick: move |_| state.set(Some(ContainerRevealState::Active)), "Active" }
            button { id: "reveal-state-inactive", onclick: move |_| state.set(Some(ContainerRevealState::Inactive)), "Inactive" }
            button { id: "reveal-visibility-natural", onclick: move |_| visibility.set(None), "Follow container" }
            button { id: "reveal-visibility-shown", onclick: move |_| visibility.set(Some(ContentRevealVisibility::Shown)), "Shown" }
            button { id: "reveal-visibility-hidden", onclick: move |_| visibility.set(Some(ContentRevealVisibility::Hidden)), "Hidden" }
            button { id: "reveal-delay-zero", onclick: move |_| delay.set(Duration::ZERO), "No delay" }
            button { id: "reveal-delay-dwell", onclick: move |_| delay.set(Duration::from_millis(180)), "180ms dwell" }
            button { id: "reveal-before", "Before probes" }
            if should_mount() {
                div { id: "reveal-probes", style: "display:grid;align-items:start;gap:12px;grid-template-columns:repeat(2,minmax(300px,1fr));margin-block:20px",
                    Probe { id: "reveal-natural" }
                    Probe { id: "reveal-inverted", content_options: ContentRevealOptions { is_reveal_inverted: true, ..ContentRevealOptions::default() } }
                    Probe { id: "reveal-preserved", content_options: ContentRevealOptions { is_layout_preserved: true, ..ContentRevealOptions::default() } }
                    Probe { id: "reveal-inverted-preserved", content_options: ContentRevealOptions { is_reveal_inverted: true, is_layout_preserved: true, ..ContentRevealOptions::default() } }
                    Probe { id: "reveal-live", is_enabled: is_enabled(), container_options: ContainerRevealOptions { force_state: state(), hover_delay: delay() }, content_options: ContentRevealOptions { force_visibility: visibility(), ..ContentRevealOptions::default() } }
                    Probe { id: "reveal-live-preserved", is_enabled: is_enabled(), container_options: ContainerRevealOptions { force_state: state(), hover_delay: delay() }, content_options: ContentRevealOptions { is_layout_preserved: true, force_visibility: visibility(), ..ContentRevealOptions::default() } }
                    Probe { id: "reveal-live-inverted", is_enabled: is_enabled(), container_options: ContainerRevealOptions { force_state: state(), hover_delay: delay() }, content_options: ContentRevealOptions { is_reveal_inverted: true, force_visibility: visibility(), ..ContentRevealOptions::default() } }
                    Probe { id: "reveal-live-inverted-preserved", is_enabled: is_enabled(), container_options: ContainerRevealOptions { force_state: state(), hover_delay: delay() }, content_options: ContentRevealOptions { is_reveal_inverted: true, is_layout_preserved: true, force_visibility: visibility() } }
                    Probe { id: "reveal-active", container_options: ContainerRevealOptions { force_state: Some(ContainerRevealState::Active), hover_delay: Duration::from_secs(1) } }
                    Probe { id: "reveal-inactive", container_options: ContainerRevealOptions { force_state: Some(ContainerRevealState::Inactive), hover_delay: Duration::from_secs(1) } }
                    Probe { id: "reveal-disabled", is_enabled: false, container_options: ContainerRevealOptions { force_state: Some(ContainerRevealState::Inactive), hover_delay: Duration::from_secs(1) }, content_options: ContentRevealOptions { force_visibility: Some(ContentRevealVisibility::Hidden), ..ContentRevealOptions::default() } }
                    NestedProbe {}
                    DomBoundaries {}
                    OutsideProbe {}
                    OverlayProbe {}
                }
                div { id: "reveal-flat-list",
                    for index in 0..500 {
                        FlatRow { key: "{index}", index }
                    }
                }
            }
            button { id: "reveal-after", "After probes" }
        }
    }
}

#[component]
fn NestedProbe() -> Element {
    let reveal = use_container_reveal(UseContainerRevealOptions::default());
    let container = reveal.get_container_props(ContainerRevealOptions {
        hover_delay: Duration::from_millis(180),
        ..ContainerRevealOptions::default()
    });
    let content = reveal.get_content_reveal_props(ContentRevealOptions::default());
    rsx! {
        div { id: "reveal-outer", class: container.class,
            style: container.style,
            span { id: "reveal-outer-target", "Outer hover target" }
            span { id: "reveal-outer-content", class: content.class, button { id: "reveal-outer-action", "Outer action" } }
            Probe { id: "reveal-inner" }
        }
    }
}

#[component]
fn DomBoundaries() -> Element {
    let hook = use_container_reveal(UseContainerRevealOptions::default());
    let automatic = hook.get_container_props(ContainerRevealOptions::default());
    let active = hook.get_container_props(ContainerRevealOptions {
        force_state: Some(ContainerRevealState::Active),
        ..ContainerRevealOptions::default()
    });
    let content = hook.get_content_reveal_props(ContentRevealOptions::default());
    rsx! {
        div {
            div { id: "reveal-aria-disabled", class: automatic.class.clone(), "aria-disabled": "true", "data-reveal-probe": "true",
                "ARIA-disabled container"
                span { id: "reveal-aria-disabled-content", class: content.class.clone(), button { id: "reveal-aria-disabled-action", "Focusable descendant" } }
            }
            button { id: "reveal-native-disabled", r#type: "button", disabled: true, class: automatic.class, "data-reveal-probe": "true",
                "Native disabled container"
                span { id: "reveal-native-disabled-content", class: content.class.clone(), "Revealed text" }
            }
            button { id: "reveal-native-active", r#type: "button", disabled: true, class: active.class, "data-reveal-probe": "true",
                "Forced-active native disabled container"
                span { id: "reveal-native-active-content", class: content.class, "Forced content" }
            }
        }
    }
}

#[component]
fn OutsideProbe() -> Element {
    let content = use_container_reveal(UseContainerRevealOptions::default())
        .get_content_reveal_props(ContentRevealOptions::default());
    rsx! { div { id: "reveal-outside", span { id: "reveal-outside-content", class: content.class, button { "Outside-container fallback" } } } }
}

#[component]
fn OverlayProbe() -> Element {
    let mut action = use_signal(String::new);
    let reveal = use_container_reveal(UseContainerRevealOptions::default());
    let container = reveal.get_container_props(ContainerRevealOptions::default());
    let content = reveal.get_content_reveal_props(ContentRevealOptions {
        is_layout_preserved: true,
        ..ContentRevealOptions::default()
    });
    rsx! {
        div { id: "reveal-overlay", class: container.class, style: "position:relative;width:280px;height:80px;background:var(--color-neutral)",
            Thumbnail { label: "Media preview" }
            span { id: "reveal-overlay-content", class: content.class, style: "position:absolute;inset-block-start:4px;inset-inline-end:4px",
                button { id: "reveal-overlay-copy", r#type: "button", onclick: move |_| action.set("Copy media".into()), "Copy media" }
                button { id: "reveal-overlay-remove", r#type: "button", onclick: move |_| action.set("Remove media".into()), "Remove media" }
            }
            output { id: "reveal-overlay-action", "{action}" }
        }
    }
}

#[component]
fn FlatRow(index: usize) -> Element {
    let reveal = use_container_reveal(UseContainerRevealOptions::default());
    let container = reveal.get_container_props(ContainerRevealOptions::default());
    let content = reveal.get_content_reveal_props(ContentRevealOptions::default());
    rsx! { div { class: container.class, "Row {index}", span { class: content.class, "Actions {index}" } } }
}

#[component]
pub fn UseContainerRevealExamples(#[props(default)] has_diagnostics: bool) -> Element {
    rsx! { section { id: "use-container-reveal-examples",
        if has_diagnostics {
            // Keep caller layout separate from optional hook style. Removing an
            // optional style must remove the old dwell declaration, not merge
            // an omitted property into a persistent formatted style string.
            style { "[data-reveal-probe] {{position:relative;width:280px;min-height:24px;padding:8px;border:1px solid var(--color-border)}} #reveal-outer {{position:relative;padding:16px;border:1px solid}}" }
        }
        NamedTemplate {} if has_diagnostics { Diagnostics {} }
    } }
}
