use astryx_dioxus::{
    Button, ButtonVariant, Card, INTERACTION_OVERLAY_CSS, SizeValue, SpacingStep, Text, TextColor,
    TextType, UseClickableContainerOptions, VisuallyHidden, use_clickable_container,
    use_clickable_container_ref, use_press_feedback,
};
use dioxus::events::{onclick, onmouseup, onpointerdown};
use dioxus::prelude::*;

const PROJECT_HREF: &str = "#project-design-tokens";

/// The two `Core/Hooks/useClickableContainer` story compositions and the CLI usage block.
#[component]
pub fn UseClickableContainerExamples() -> Element {
    let mut jumps = use_signal(|| 0);
    rsx! {
        document::Style { "{INTERACTION_OVERLAY_CSS}" }
        document::Style { "
            .demo-clickable-quote {{
                position: relative;
                cursor: pointer;
                border-radius: var(--radius-element);
                border-inline-start: var(--border-width) solid var(--color-border-emphasized);
                padding: var(--spacing-2) var(--spacing-3);
            }}
            .demo-clickable-quote > p {{ margin: var(--spacing-1) 0 0; }}
            .demo-clickable-quote:has(:focus-visible) {{
                outline: var(--focus-outline-width) var(--focus-outline-style) var(--focus-outline-color);
                outline-offset: var(--focus-outline-offset);
            }}
            .demo-clickable-unpainted:active {{ background-color: var(--color-overlay-pressed); }}
        " }
        section { id: "use-clickable-container-examples",
            h2 { "Core/Hooks/useClickableContainer" }
            h3 { "Pressable surface without Card chrome" }
            PressableQuote { id: "ucc-quote", label: "Jump to the quoted message", on_press: move |_| jumps += 1,
                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Replying to Alex" }
                p { id: "ucc-quote-copy", "Can we move the review to Thursday? The "
                    a { id: "ucc-agenda-link", href: "#ucc-agenda", "agenda" }
                    " is in the doc."
                }
            }
            p { id: "ucc-jumps", if jumps() == 0 { "Not jumped yet" } else { "Jumped {jumps}×" } }
            h3 { "Pressable surface without Card chrome (link)" }
            PressableQuote { id: "ucc-link", label: "Open the quoted message", href: "#ucc-message-42",
                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Replying to Alex" }
                p { "Can we move the review to Thursday?" }
            }
            h3 { "useClickableContainer — Clickable Project Card" }
            ProjectCard {}
            details { id: "ucc-more",
                summary { "Proxy and disabled behavior without press feedback" }
                UnpaintedProxy {}
                DirectNavigation {}
            }
            p { id: "ucc-agenda", "Review agenda" }
            p { id: "ucc-message-42", "Original quoted message" }
            p { id: "project-design-tokens", "Design tokens project" }
            p { id: "team-design-systems", "Design Systems team" }
        }
    }
}

#[component]
fn PressableQuote(
    id: &'static str,
    label: &'static str,
    #[props(default)] href: Option<&'static str>,
    #[props(default)] on_press: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let container = use_clickable_container_ref();
    let action = use_clickable_container_ref();
    let bindings = use_clickable_container(UseClickableContainerOptions {
        href: href.map(str::to_owned),
        interactive_ref: Some(action.clone()),
        on_click: on_press,
        ..UseClickableContainerOptions::new(container)
    });
    let feedback = use_press_feedback();
    let mount_feedback = feedback.on_mounted;
    rsx! {
        div {
            id, class: "demo-clickable-quote astryx-interaction-overlay--background-color",
            "data-astryx-container-press": "true",
            onmounted: move |event: MountedEvent| {
                bindings.on_mounted.call(event.clone());
                mount_feedback.call(event);
            },
            onclick: bindings.on_click,
            onmouseup: bindings.on_mouse_up,
            onpointerdown: bindings.on_pointer_down,
            ..feedback.attributes,
            // Clipping here deliberately retains the primary control's native Tab stop.
            VisuallyHidden {
                if let Some(href) = href {
                    a { href, "data-astryx-container-action": "", onmounted: move |event| action.mount(event), "{label}" }
                } else {
                    button {
                        r#type: "button", "data-astryx-container-action": "",
                        onmounted: move |event| action.mount(event),
                        onclick: move |event| { if let Some(callback) = on_press { callback.call(event); } },
                        "{label}"
                    }
                }
            }
            {children}
        }
    }
}

#[component]
fn ProjectCard() -> Element {
    let mut opens = use_signal(|| 0);
    let mut is_starred = use_signal(|| false);
    let container = use_clickable_container_ref();
    let project_link = use_clickable_container_ref();
    let bindings = use_clickable_container(UseClickableContainerOptions {
        href: Some(PROJECT_HREF.into()),
        interactive_ref: Some(project_link.clone()),
        ..UseClickableContainerOptions::new(container)
    });
    rsx! {
        Card {
            id: "ucc-project", width: SizeValue::from(360), padding: SpacingStep::Four,
            onmounted: bindings.on_mounted,
            attributes: vec![onclick(bindings.on_click), onmouseup(bindings.on_mouse_up), onpointerdown(bindings.on_pointer_down)],
            div { style: "display:flex;justify-content:space-between;align-items:center;gap:var(--spacing-2)",
                h4 {
                    a { id: "ucc-project-link", href: PROJECT_HREF, onmounted: move |event| project_link.mount(event),
                        onclick: move |_| opens += 1,
                        "Design tokens"
                    }
                }
                Button { id: "ucc-star", label: if is_starred() { "Starred" } else { "Star" },
                    variant: ButtonVariant::Secondary, onclick: move |_| is_starred.toggle() }
            }
            p { id: "ucc-project-copy", "Color, spacing and type tokens shared by every product surface." }
            p { "Owned by " a { id: "ucc-owner", href: "#team-design-systems", "Design Systems" } }
        }
        p { id: "ucc-project-opens", if opens() == 1 { "Project opened 1 time" } else { "Project opened {opens} times" } }
    }
}

#[component]
fn UnpaintedProxy() -> Element {
    let mut is_disabled = use_signal(|| false);
    let mut activations = use_signal(|| 0);
    let mut nested_activations = use_signal(|| 0);
    let container = use_clickable_container_ref();
    let primary = use_clickable_container_ref();
    let bindings = use_clickable_container(UseClickableContainerOptions {
        interactive_ref: Some(primary.clone()),
        is_disabled: is_disabled(),
        ..UseClickableContainerOptions::new(container)
    });
    rsx! {
        button { id: "ucc-disable", r#type: "button", onclick: move |_| is_disabled.toggle(),
            if is_disabled() { "Enable the proxy surface" } else { "Disable the proxy surface" }
        }
        div { id: "ucc-proxy", class: "demo-clickable-unpainted",
            onmounted: bindings.on_mounted,
            onclick: bindings.on_click,
            onmouseup: bindings.on_mouse_up,
            onpointerdown: bindings.on_pointer_down,
            p { "This surface delegates to the primary button but owns no press feedback." }
            button { id: "ucc-proxy-primary", r#type: "button", disabled: is_disabled(),
                onmounted: move |event| primary.mount(event),
                onclick: move |_| activations += 1, "Primary action" }
            button { id: "ucc-proxy-secondary", r#type: "button", onclick: move |_| nested_activations += 1,
                span { id: "ucc-proxy-secondary-label", "Independent action" }
            }
        }
        p { id: "ucc-proxy-count", "Primary activations: {activations}" }
        p { id: "ucc-secondary-count", "Independent activations: {nested_activations}" }
    }
}

#[component]
fn DirectNavigation() -> Element {
    let mut is_disabled = use_signal(|| false);
    let current = use_clickable_container_ref();
    let new_tab = use_clickable_container_ref();
    let current = use_clickable_container(UseClickableContainerOptions {
        href: Some(PROJECT_HREF.into()),
        is_disabled: is_disabled(),
        ..UseClickableContainerOptions::new(current)
    });
    let new_tab = use_clickable_container(UseClickableContainerOptions {
        href: Some(PROJECT_HREF.into()),
        target: Some("_blank".into()),
        is_disabled: is_disabled(),
        ..UseClickableContainerOptions::new(new_tab)
    });
    rsx! {
        button { id: "ucc-disable-navigation", r#type: "button", onclick: move |_| is_disabled.toggle(),
            if is_disabled() { "Enable navigation surfaces" } else { "Disable navigation surfaces" }
        }
        div { id: "ucc-direct", onmounted: current.on_mounted, onclick: current.on_click,
            onmouseup: current.on_mouse_up, onpointerdown: current.on_pointer_down,
            "Follow the " a { href: PROJECT_HREF, "project" } " in this tab."
        }
        div { id: "ucc-blank", onmounted: new_tab.on_mounted, onclick: new_tab.on_click,
            onmouseup: new_tab.on_mouse_up, onpointerdown: new_tab.on_pointer_down,
            "Open the " a { href: PROJECT_HREF, target: "_blank", rel: "noopener", "project" } " in a new tab."
        }
    }
}
