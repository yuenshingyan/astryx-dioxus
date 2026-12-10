use dioxus::prelude::*;

use astryx_dioxus::{
    Avatar, AvatarSize, Badge, BadgeVariant, Card, Carousel, CarouselHandle, CarouselProps,
    CarouselSlide, CarouselWithControls, Heading, HeadingLevel, SizeValue, SpacingStep, Stack,
    StackAlignment, StackDirection, Text, TextColor, TextType, TextWeight,
};

#[path = "use_snap_paging.rs"]
mod use_snap_paging;

use use_snap_paging::UseSnapPagingExamples;

#[component]
pub(super) fn CarouselExamples() -> Element {
    let slides = [
        ("Design", "Create wireframes and prototypes."),
        ("Develop", "Build components and pages."),
        ("Test", "Write tests and fix bugs."),
        ("Deploy", "Ship to production."),
        ("Monitor", "Track performance and errors."),
    ]
    .into_iter()
    .map(|(title, body)| CarouselSlide {
        key: title.to_owned(),
        content: rsx! {
            Card { padding: SpacingStep::Three, style: "min-width:200px",
                Stack { direction: StackDirection::Vertical, gap: SpacingStep::One,
                    Heading { level: HeadingLevel::Five, "{title}" }
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{body}" }
                }
            }
        },
    })
    .collect();
    rsx! {
        section { id: "carousel-examples",
            h2 { "Carousel" }
            div { style: "max-width:500px",
                Carousel { label: "Workflow steps", slides, gap: SpacingStep::Two, has_snap: true, has_buttons: false }
            }
            CarouselCards {}
            CarouselSnap {}
            UseSnapPagingExamples {}
            CarouselLoop {}
            CarouselHandleExample {}
            p { "Keep essential instructions and actions outside horizontally scrolling content. These carousels never advance automatically." }
            p { "Try Shift + mouse wheel over either row below. The first scrolls left to right; the second is right to left." }
            div { style: "width:220px;max-width:100%",
                Carousel { label: "No fade example", slides: vec![CarouselSlide {
                    key: "wide".to_owned(), content: rsx! { div { style: "width:320px", "Wide slide without edge fade" } },
                }], has_edge_fade: false, has_buttons: false }
            }
            div { style: "width:220px;max-width:100%", dir: "rtl",
                Carousel { label: "Navigation example", slides: ["One", "Two", "Three"].into_iter().map(|name| CarouselSlide {
                    key: name.to_owned(), content: rsx! { div { style: "width:200px;padding-block:16px", "{name}" } },
                }).collect::<Vec<_>>() }
            }
        }
    }
}

#[component]
fn CarouselCards() -> Element {
    let slides = [
        ("Design System", "Tokens, components, and patterns"),
        ("Documentation", "API reference and usage guides"),
        ("Sandbox", "Visual testing and previews"),
        ("Library", "Component and hook information"),
        ("Contributing", "Open source development"),
    ]
    .into_iter()
    .map(|(title, description)| CarouselSlide {
        key: title.to_owned(),
        content: rsx! {
            Card { width: SizeValue::from(200), min_height: SizeValue::from(100),
                Stack { direction: StackDirection::Vertical, gap: SpacingStep::One,
                    Text { weight: TextWeight::Bold, "{title}" }
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{description}" }
                }
            }
        },
    })
    .collect();

    rsx! {
        h3 { "Carousel — Cards" }
        Stack { direction: StackDirection::Vertical, gap: SpacingStep::Three,
            padding: SpacingStep::Two, max_width: SizeValue::from(520),
            Text { weight: TextWeight::Bold, "Browse features" }
            Carousel { label: "Feature cards", slides, gap: SpacingStep::Two, has_snap: true }
        }
    }
}

#[component]
fn CarouselLoop() -> Element {
    let mut handle = use_signal(|| None::<CarouselHandle>);
    let slides = ["Spring", "Summer", "Autumn", "Winter"]
        .into_iter()
        .map(|name| CarouselSlide {
            key: name.to_owned(),
            content: rsx! { Card { width: SizeValue::from(200), "{name}" } },
        })
        .collect();
    rsx! {
        div { id: "carousel-loop-example",
            h3 { "Looping carousel" }
            p { "Use either arrow to wrap through the seasons, or jump directly to Summer." }
            button {
                r#type: "button",
                disabled: handle.read().is_none(),
                onclick: move |_| {
                    if let Some(handle) = handle.read().as_ref() {
                        handle.scroll_to(1);
                    }
                },
                "Jump to Summer"
            }
            div { style: "width:220px;max-width:100%",
                CarouselWithControls {
                    carousel: CarouselProps {
                        label: "Carousel".to_owned(),
                        slides,
                        gap: SpacingStep::One,
                        padding: Some(SpacingStep::Two),
                        has_snap: true,
                        has_buttons: true,
                        has_edge_fade: true,
                        previous_label: "Previous slides".to_owned(),
                        next_label: "Next slides".to_owned(),
                        slide_label: None,
                        class: String::new(),
                    },
                    has_loop: true,
                    on_ready: move |value| handle.set(Some(value)),
                }
            }
        }
    }
}

/// Keeps the last handle after removal so its lifecycle contract can be exercised.
#[component]
fn CarouselHandleExample() -> Element {
    let mut handle = use_signal(|| None::<CarouselHandle>);
    let mut is_mounted = use_signal(|| true);
    let mut availability = use_signal(|| "Not queried".to_owned());
    let mut query_count = use_signal(|| 0);
    rsx! {
        div { id: "carousel-handle-example",
            h3 { "Imperative navigation" }
            button { r#type: "button", "data-action": "next",
                onclick: move |_| { if let Some(value) = handle.read().as_ref() { value.scroll_next(); } },
                "Next"
            }
            button { r#type: "button", "data-action": "previous",
                onclick: move |_| { if let Some(value) = handle.read().as_ref() { value.scroll_prev(); } },
                "Previous"
            }
            button { r#type: "button", "data-action": "index",
                onclick: move |_| { if let Some(value) = handle.read().as_ref() { value.scroll_to(1); } },
                "Second slide"
            }
            button { r#type: "button", "data-action": "last",
                onclick: move |_| { if let Some(value) = handle.read().as_ref() { value.scroll_to(99); } },
                "Last slide (clamped index)"
            }
            button { r#type: "button", "data-action": "query",
                disabled: handle.read().is_none(),
                onclick: move |_| {
                    let value = handle.read().clone();
                    spawn(async move {
                        if let Some(value) = value {
                            let previous = value.can_scroll_prev().await;
                            let next = value.can_scroll_next().await;
                            availability.set(format!("previous={previous};next={next}"));
                            query_count += 1;
                        }
                    });
                },
                "Query availability"
            }
            output { "data-query-count": "{query_count}", "{availability}" }
            button { r#type: "button", "data-action": "remove",
                onclick: move |_| is_mounted.set(false), "Remove carousel"
            }
            if is_mounted() {
                div { style: "width:220px;max-width:100%",
                    CarouselWithControls {
                        carousel: CarouselProps {
                            label: "Handle example".to_owned(),
                            slides: ["First", "Second", "Third"].into_iter().map(|name| CarouselSlide {
                                key: name.to_owned(),
                                content: rsx! { div { style: "width:200px;padding-block:16px", "{name}" } },
                            }).collect(),
                            gap: SpacingStep::Two,
                            padding: Some(SpacingStep::Two),
                            has_snap: false,
                            has_buttons: true,
                            has_edge_fade: true,
                            previous_label: "Previous slides".to_owned(),
                            next_label: "Next slides".to_owned(),
                            slide_label: None,
                            class: String::new(),
                        },
                        on_ready: move |value| handle.set(Some(value)),
                    }
                }
            }
        }
    }
}

#[component]
fn CarouselSnap() -> Element {
    let slides = [
        ("Alice Chen", "Engineering Lead", BadgeVariant::BLUE),
        ("Bob Smith", "Product Designer", BadgeVariant::PURPLE),
        ("Carol Davis", "Product Manager", BadgeVariant::GREEN),
        ("Andrew Thomas", "Design Manager", BadgeVariant::RED),
        ("Gina Wilson", "Software Engineer", BadgeVariant::ORANGE),
    ]
    .into_iter()
    .map(|(name, role, variant)| CarouselSlide {
        key: name.to_owned(),
        content: rsx! {
            Card { width: SizeValue::from(180), min_height: SizeValue::from(140),
                Stack { direction: StackDirection::Vertical, gap: SpacingStep::Three, h_align: StackAlignment::Center,
                    Avatar { name, size: AvatarSize::Large }
                    Stack { direction: StackDirection::Vertical, gap: SpacingStep::One, h_align: StackAlignment::Center,
                        Text { weight: TextWeight::Bold, "{name}" }
                        Badge { label: role, variant }
                    }
                }
            }
        },
    })
    .collect();

    rsx! {
        h3 { "Carousel — Snap" }
        Stack { direction: StackDirection::Vertical, gap: SpacingStep::Three,
            padding: SpacingStep::Two, max_width: SizeValue::from(520),
            Text { weight: TextWeight::Bold, "Team members" }
            Carousel { label: "Team members", slides, gap: SpacingStep::Two, has_snap: true, has_buttons: true }
        }
    }
}
