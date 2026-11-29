use dioxus::prelude::*;

use astryx_dioxus::{
    Avatar, AvatarSize, Button, ButtonVariant, ControlledHoverCard, Heading, HeadingLevel,
    HoverCard, HoverCardOptions, HoverCardWithOptions, LayerPlacement, use_hover_card,
};

#[component]
pub(super) fn HoverCardExamples() -> Element {
    let mut is_open = use_signal(|| false);
    let mut requests = use_signal(|| 0);
    let mut last_request = use_signal(|| None);
    let request_summary = match last_request() {
        Some(true) => " (open)",
        Some(false) => " (close)",
        None => "",
    };
    rsx! {
        section { id: "hover-card-examples",
            h2 { "HoverCard" }
            HoverCardShowcase {}
            HoverCardHookUsage {}
            HoverCardInlineTextHoverCard {}
            HoverCardInteractiveContent {}
            HoverCardProfileHoverCard {}
            div { id: "controlled-hover-card-example",
                h3 { "Caller-controlled preview" }
                p { "Pointer and focus don't change visibility. Escape requests closure; the caller keeps the preview open until you choose Close preview." }
                button { id: "controlled-hover-card-show", onclick: move |_| is_open.set(true),
                    "Show preview"
                }
                ControlledHoverCard {
                    label: "Project preview",
                    is_open: is_open(),
                    on_open_change: move |next: bool| {
                        requests += 1;
                        last_request.set(Some(next));
                    },
                    content: rsx! {
                        p { "Design review is on Friday." }
                        button { id: "controlled-hover-card-close", onclick: move |_| is_open.set(false),
                            "Close preview"
                        }
                    },
                    button { id: "controlled-hover-card-trigger", "Project notes" }
                }
                output { id: "controlled-hover-card-requests", "Visibility requests: {requests}{request_summary}" }
            }
        }
    }
}

#[component]
fn HoverCardShowcase() -> Element {
    rsx! {
        HoverCardWithOptions {
            options: HoverCardOptions { is_default_open: true, ..Default::default() },
            content: rsx! {
                div { style: "inline-size:240px;max-inline-size:100%",
                    div { style: "display:flex;align-items:center;gap:var(--spacing-2)",
                        Avatar { name: "Jane Doe", size: AvatarSize::Large }
                        div {
                            Heading { level: HeadingLevel::Five, "Jane Doe" }
                            span { "Software Engineer" }
                        }
                    }
                    p { "Building great products with great people." }
                }
            },
            Button { id: "hover-card-trigger", label: "@janedoe", variant: ButtonVariant::Ghost }
        }
    }
}

#[component]
fn HoverCardHookUsage() -> Element {
    let card = use_hover_card(HoverCardOptions {
        placement: LayerPlacement::Below,
        delay: 100,
        is_default_open: true,
        label: Some("Alex Morgan".to_owned()),
        ..Default::default()
    });
    rsx! {
        div { style: "min-block-size:220px",
            h3 { "useHoverCard — Profile Preview" }
            button {
                id: card.trigger_id.clone(),
                "aria-haspopup": "dialog",
                "aria-controls": card.is_open.then(|| card.id.clone()),
                "aria-expanded": card.is_open.to_string(),
                "Hover profile"
            }
            {card.render_hover_card(rsx! {
                strong { "Alex Morgan" }
                div { "Staff designer · Product systems" }
                div { "Owns interaction patterns for overlays and navigation." }
            })}
        }
    }
}

#[component]
fn HoverCardInlineTextHoverCard() -> Element {
    rsx! {
        div {
            h3 { "HoverCard — Definition" }
            p {
                "The component uses a "
                HoverCard {
                    content: rsx! {
                        div { style: "max-inline-size:200px",
                            strong { "Focus trap" }
                            div { "A pattern that keeps keyboard focus inside a container, preventing it from moving to elements outside." }
                        }
                    },
                    "focus trap"
                }
                " to keep keyboard navigation inside the "
                HoverCard {
                    content: rsx! {
                        div { style: "max-inline-size:200px",
                            strong { "Modal dialog" }
                            div { "An overlay that blocks interaction with the rest of the page until the user responds." }
                        }
                    },
                    "modal dialog"
                }
                "."
            }
        }
    }
}

#[component]
fn HoverCardInteractiveContent() -> Element {
    rsx! {
        div {
            h3 { "HoverCard — Link Preview" }
            p {
                "Read more in the "
                HoverCard {
                    placement: LayerPlacement::Below,
                    content: rsx! {
                        div { style: "max-inline-size:280px",
                            strong { "Getting Started Guide" }
                            div { "Learn how to set up your first project, invite team members, and configure your workspace." }
                            small { "docs.example.com/getting-started" }
                        }
                    },
                    a { href: "#", "Getting Started Guide" }
                }
                "."
            }
        }
    }
}

#[component]
fn HoverCardProfileHoverCard() -> Element {
    rsx! {
        div {
            h3 { "HoverCard — Profile Preview" }
            HoverCard {
                placement: LayerPlacement::Below,
                content: rsx! {
                    div { style: "display:flex;align-items:flex-start;gap:var(--spacing-3);max-inline-size:280px",
                        Avatar { name: "Jane Doe", size: AvatarSize::Large }
                        div {
                            strong { "Jane Doe" }
                            div { "Design Systems Engineer" }
                            div { "Crafting accessible, scalable design systems for modern teams." }
                            small { "March 2024" }
                        }
                    }
                },
                Button { label: "@janedoe", variant: ButtonVariant::Ghost }
            }
        }
    }
}
