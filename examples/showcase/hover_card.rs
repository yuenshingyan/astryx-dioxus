use dioxus::prelude::*;

use astryx_dioxus::{
    Avatar, AvatarSize, Button, ButtonVariant, ControlledHoverCard, Heading, HeadingLevel,
    HoverCard, HoverCardEvents, HoverCardFocusTrigger, HoverCardIndication, HoverCardOptions,
    HoverCardRenderProps, HoverCardTouchTrigger, HoverCardWithOptions, LayerPlacement,
    PopoverAlignment, use_hover_card, use_hover_card_with_events,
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
            HoverCardHookPolicyProbe {}
            HoverCardEntitySummary {}
            HoverCardHookLinkPreview {}
            HoverCardInlineTextHoverCard {}
            HoverCardInteractiveContent {}
            HoverCardProfileHoverCard {}
            HoverCardPolicyExamples {}
            HoverCardClosureExamples {}
            HoverCardContextExamples {}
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
                id: card.r#ref().to_owned(),
                "aria-haspopup": "dialog",
                "aria-controls": card.is_open.then(|| card.id.clone()),
                "aria-expanded": card.is_open.to_string(),
                "Hover profile"
            }
            {card.render_hover_card_with_props(rsx! {
                strong { "Alex Morgan" }
                div { "Staff designer · Product systems" }
                div { "Owns interaction patterns for overlays and navigation." }
            }, HoverCardRenderProps {
                placement: Some(LayerPlacement::Below),
                alignment: Some(PopoverAlignment::Center),
                ..Default::default()
            })}
        }
    }
}

// A direct-hook probe keeps policy checks independent of the component wrapper.
#[component]
fn HoverCardHookPolicyProbe() -> Element {
    let mut focus_trigger = use_signal(HoverCardFocusTrigger::default);
    let mut has_custom_delays = use_signal(|| false);
    let mut is_roving_stop = use_signal(|| false);
    let mut touch_trigger = use_signal(HoverCardTouchTrigger::default);
    let mut is_enabled = use_signal(|| true);
    let card = use_hover_card(HoverCardOptions {
        focus_trigger: focus_trigger(),
        touch_trigger: touch_trigger(),
        is_enabled: is_enabled(),
        delay: if has_custom_delays() { 650 } else { 300 },
        hide_delay: if has_custom_delays() { 400 } else { 200 },
        ..Default::default()
    });
    let show = card.clone();
    let hide = card.clone();
    rsx! {
        div { id: "hover-hook-policy-probe",
            h3 { "useHoverCard — Focus and timing policies" }
            label {
                "Focus policy "
                select { id: "hover-hook-focus", onchange: move |event| {
                    focus_trigger.set(match event.value().as_str() {
                        "always" => HoverCardFocusTrigger::Always,
                        "never" => HoverCardFocusTrigger::Never,
                        _ => HoverCardFocusTrigger::Auto,
                    });
                },
                    option { value: "auto", "Auto" }
                    option { value: "always", "Always" }
                    option { value: "never", "Never" }
                }
            }
            label {
                "Touch policy "
                select { id: "hover-hook-touch", onchange: move |event| {
                    touch_trigger.set(match event.value().as_str() {
                        "tap" => HoverCardTouchTrigger::Tap,
                        "none" => HoverCardTouchTrigger::None,
                        _ => HoverCardTouchTrigger::Auto,
                    });
                },
                    option { value: "auto", "Auto" }
                    option { value: "tap", "Tap" }
                    option { value: "none", "None" }
                }
            }
            button { id: "hover-hook-enabled", onclick: move |_| is_enabled.toggle(),
                "Toggle hover/focus enablement"
            }
            button { id: "hover-hook-delays", onclick: move |_| has_custom_delays.toggle(),
                "Toggle 650/400 ms delays"
            }
            div { id: "hover-hook-direction",
                div { id: card.r#ref().to_owned(), tabindex: if is_roving_stop() { 0 } else { -1 },
                    onkeydown: move |event| {
                        if event.key() == Key::ArrowRight {
                            is_roving_stop.set(true);
                        }
                    },
                    button { id: "hover-hook-child", "Preview project" }
                }
            }
            {card.render_hover_card(rsx! { p { "Supplementary project details" } })}
            button { id: "hover-hook-show", onclick: move |_| show.show(), "Show preview" }
            button { id: "hover-hook-hide", onclick: move |_| hide.hide(), "Hide preview" }
        }
    }
}

#[component]
fn HoverCardEntitySummary() -> Element {
    let mut is_open = use_signal(|| None);
    let mut shows = use_signal(|| 0);
    let mut hides = use_signal(|| 0);
    let card = use_hover_card_with_events(
        HoverCardOptions {
            delay: 650,
            hide_delay: 400,
            is_open: is_open(),
            ..Default::default()
        },
        HoverCardEvents {
            on_show: Some(EventHandler::new(move |()| shows += 1)),
            on_hide: Some(EventHandler::new(move |()| hides += 1)),
        },
    );
    let show = card.clone();
    let hide = card.clone();
    let description = format!("entity-summary-hint {}", card.described_by());
    rsx! {
        div { id: "hover-card-entity-example",
            h3 { "useHoverCard — Entity Summary" }
            p { id: "entity-summary-hint", "Preview supplementary project information." }
            div { style: "display:flex;align-items:center;gap:var(--spacing-4)",
                span { id: card.position_ref(), dir: "rtl", "Project Orion" }
                div { id: card.interaction_ref(), role: "group", tabindex: 0,
                    "aria-describedby": description,
                    span { "Preview project" }
                }
            }
            {card.render_hover_card_with_props(rsx! {
                strong { "Project Orion" }
                dl {
                    dt { "Status" }
                    dd { "In review" }
                    dt { "Milestone" }
                    dd { "Design handoff" }
                }
            }, HoverCardRenderProps {
                placement: Some(LayerPlacement::Start),
                alignment: Some(PopoverAlignment::Start),
                class: Some("project-preview".to_owned()),
                style: Some("min-inline-size:12rem".to_owned()),
            })}
            button { id: "entity-summary-show", onclick: move |_| show.show(), "Show now" }
            button { id: "entity-summary-hide", onclick: move |_| hide.hide(), "Hide now" }
            label {
                "Visibility mode "
                select { id: "entity-summary-mode", onchange: move |event| {
                        is_open.set(match event.value().as_str() {
                            "open" => Some(true),
                            "closed" => Some(false),
                            _ => None,
                        });
                    },
                    option { value: "auto", "Automatic" }
                    option { value: "open", "Hold open" }
                    option { value: "closed", "Hold closed" }
                }
            }
            output { id: "entity-summary-events", "Shown: {shows}; hidden: {hides}" }
        }
    }
}

#[component]
fn HoverCardHookLinkPreview() -> Element {
    let card = use_hover_card(HoverCardOptions {
        placement: LayerPlacement::Below,
        ..Default::default()
    });
    let style = format!("anchor-name:{}", card.anchor_id);
    rsx! {
        div { id: "hover-card-hook-link-example",
            h3 { "useHoverCard — Link Preview" }
            a { id: card.interaction_ref(), style, href: "#hover-card-examples",
                "aria-describedby": card.described_by().to_owned(),
                "Project documentation"
            }
            {card.render_hover_card(rsx! {
                strong { "Project documentation" }
                p { "Browse team practices, release notes, and onboarding resources." }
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

// This component deliberately accepts no ref: HoverCard binds its DOM root.
#[component]
fn HoverCardClosureTrigger() -> Element {
    rsx! { button { "First element trigger" } }
}

#[component]
fn HoverCardClosureExamples() -> Element {
    let missing: Option<Element> = None;
    let count = 42;
    rsx! {
        div { id: "hover-card-closure-examples",
            h3 { "HoverCard — Supplementary preview contracts" }
            p { "These previews add context; required actions belong outside them." }
            for is_enabled in [true, false] {
                div { id: "hover-closure-enabled-{is_enabled}",
                    HoverCardWithOptions {
                        options: HoverCardOptions { is_enabled, ..Default::default() },
                        content: rsx! { strong { "Supplementary details" } p { "No required actions." } },
                        button { "Enabled: {is_enabled}" }
                    }
                }
            }
            div { id: "hover-closure-text",
                HoverCard { content: rsx! { strong { "Text preview" } }, "Text" }
            }
            div { id: "hover-closure-number",
                HoverCard { content: rsx! { strong { "Number preview" } }, "{count}" }
            }
            div { id: "hover-closure-mixed",
                HoverCard {
                    content: rsx! { strong { "Mixed preview" } },
                    "Edited {count}"
                    if false { "absent" }
                    {missing}
                }
            }
            div { id: "hover-closure-first-element",
                HoverCard {
                    label: "Supplementary profile",
                    content: rsx! { strong { "Profile" } p { "Rich supplementary biography." } },
                    HoverCardClosureTrigger {}
                    button { "Second element is not the trigger" }
                }
            }
        }
    }
}

// Exercise client corrective hosting without changing the component's ownership.
#[component]
fn HoverCardContextExamples() -> Element {
    rsx! {
        div { id: "hover-card-context-examples",
            h3 { "HoverCard — Hosting contexts" }
            div { id: "hover-context-block",
                HoverCard { content: rsx! { p { "Block preview" } }, "Block term" }
            }
            div { id: "hover-context-paragraph",
                p {
                    "Paragraph with "
                    HoverCard { content: rsx! { p { "Paragraph preview" } }, "paragraph term" }
                }
            }
            div { id: "hover-context-heading",
                h4 {
                    "Heading with "
                    HoverCard { content: rsx! { p { "Heading preview" } }, "heading term" }
                }
            }
            div { id: "hover-context-link",
                a { href: "#hover-card-context-examples",
                    HoverCard { content: rsx! { p { "Link preview" } }, "link term" }
                }
            }
            div { id: "hover-context-nested",
                p {
                    a { href: "#hover-card-context-examples",
                        strong {
                            HoverCard { content: rsx! { p { "Nested preview" } }, "nested term" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn HoverCardPolicyExamples() -> Element {
    rsx! {
        div { id: "hover-card-policy-examples",
            h3 { "HoverCard — Trigger policies" }
            for (name, focus_trigger) in [
                ("auto", HoverCardFocusTrigger::Auto),
                ("always", HoverCardFocusTrigger::Always),
                ("never", HoverCardFocusTrigger::Never),
            ] {
                div { id: "hover-focus-{name}",
                    HoverCardWithOptions {
                        options: HoverCardOptions { focus_trigger, ..Default::default() },
                        content: rsx! { "Focus policy: {name}" },
                        div { tabindex: -1,
                            button { "Nested focus target ({name})" }
                        }
                    }
                }
            }
            for (name, touch_trigger) in [
                ("auto", HoverCardTouchTrigger::Auto),
                ("tap", HoverCardTouchTrigger::Tap),
                ("none", HoverCardTouchTrigger::None),
            ] {
                div { id: "hover-touch-{name}",
                    HoverCardWithOptions {
                        options: HoverCardOptions { touch_trigger, ..Default::default() },
                        content: rsx! { "Touch policy: {name}" },
                        button { "Tap target ({name})" }
                    }
                }
            }
            for (name, indication) in [
                ("auto", HoverCardIndication::Auto),
                ("true", HoverCardIndication::Yes),
                ("false", HoverCardIndication::No),
            ] {
                div { id: "hover-indication-{name}",
                    HoverCardWithOptions {
                        has_hover_indication: indication,
                        content: rsx! { "Text preview" },
                        "Text trigger"
                    }
                    HoverCardWithOptions {
                        has_hover_indication: indication,
                        content: rsx! { "Element preview" },
                        button { "Element trigger" }
                    }
                }
            }
        }
    }
}
