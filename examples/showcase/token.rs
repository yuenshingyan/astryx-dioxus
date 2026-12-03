use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, BadgeVariant, HStack, Icon, IconSize, SpacingStep, StackCrossAlignment, StackWrap, Text,
    TextColor, TextType, Token, TokenColor, TokenSize, VStack,
};

const TAG: &str = "M3 4h9l9 9-8 8-10-10Zm5 3h.01";

#[component]
fn DemoIcon(path: &'static str) -> Element {
    rsx! { Icon { size: IconSize::Small, icon: rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", path { d: path } }
    } } }
}

#[component]
fn TokenRemovable() -> Element {
    let mut is_present = use_signal(|| [[true; 3]; 2]);
    let mut removed = use_signal(Vec::<(usize, usize, &'static str)>::new);
    let last_removed = removed.read().last().copied();
    let groups = [
        (
            "Active filters",
            [
                ("Status: Open", TokenColor::GREEN),
                ("Priority: High", TokenColor::RED),
                ("Team: Design", TokenColor::PURPLE),
            ],
        ),
        (
            "Selected recipients",
            [
                ("Sarah Chen", TokenColor::BLUE),
                ("Alex Rivera", TokenColor::BLUE),
                ("Jordan Lee", TokenColor::BLUE),
            ],
        ),
    ];
    rsx! {
        VStack { id: "token-removable", gap: SpacingStep::Ten,
            for (group_index, (group, items)) in groups.into_iter().enumerate() {
                VStack { key: "{group}", gap: SpacingStep::Two,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{group}" }
                    HStack { gap: SpacingStep::Two, wrap: StackWrap::Wrap,
                        for (item_index, (label, color)) in items.into_iter().enumerate().filter(|(index, _)| is_present()[group_index][*index]) {
                            Token { key: "{label}", label, color,
                                on_remove: move |_| {
                                    is_present.write()[group_index][item_index] = false;
                                    removed.write().push((group_index, item_index, label));
                                },
                            }
                        }
                    }
                }
            }
            VStack { gap: SpacingStep::Two,
                div {
                    button { r#type: "button", disabled: last_removed.is_none(), onclick: move |_| {
                        if let Some((group_index, item_index, _)) = removed.write().pop() {
                            is_present.write()[group_index][item_index] = true;
                        }
                    }, "Undo last removal" }
                }
                output {
                    if let Some((_, _, label)) = last_removed { "Last removed: {label}." }
                }
            }
        }
    }
}

#[component]
fn TokenClickable() -> Element {
    let mut selection = use_signal(|| None::<(&'static str, &'static str)>);
    rsx! {
        VStack { id: "token-clickable", gap: SpacingStep::Four,
            Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Click a token to view details" }
            HStack { gap: SpacingStep::Two, wrap: StackWrap::Wrap,
                for (label, color, details) in [
                    ("Bug", TokenColor::RED, "Reports that something is not working as expected."),
                    ("Feature", TokenColor::BLUE, "Requests for new capabilities."),
                    ("Enhancement", TokenColor::GREEN, "Improvements to existing capabilities."),
                    ("Documentation", TokenColor::GRAY, "Updates to guides and reference materials."),
                ] {
                    Token { key: "{label}", label, color, on_click: move |_| selection.set(Some((label, details))) }
                }
            }
            output {
                if let Some((label, details)) = selection() { "{label}: {details}" }
            }
        }
    }
}

#[component]
fn TokenShowcase() -> Element {
    rsx! {
        HStack { id: "token-showcase", gap: SpacingStep::Two, v_align: StackCrossAlignment::Center,
            Token { label: "Default" }
            Token { label: "Removable", color: TokenColor::BLUE, on_remove: |_| {} }
            Token { label: "Design", color: TokenColor::PURPLE, icon: rsx! { ShowcaseTagIcon {} } }
        }
    }
}

// Heroicons 2.2.0, 24px outline TagIcon (MIT; see THIRD_PARTY_NOTICES.md).
#[component]
fn ShowcaseTagIcon() -> Element {
    rsx! {
        Icon { size: IconSize::Small, color: "inherit", icon: rsx! {
            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
                stroke_linecap: "round", stroke_linejoin: "round",
                path { d: "M9.568 3H5.25A2.25 2.25 0 0 0 3 5.25v4.318c0 .597.237 1.17.659 1.591l9.581 9.581c.699.699 1.78.872 2.607.33a18.095 18.095 0 0 0 5.223-5.223c.542-.827.369-1.908-.33-2.607L11.16 3.66A2.25 2.25 0 0 0 9.568 3Z" }
                path { d: "M6 6h.008v.008H6V6Z" }
            }
        } }
    }
}

#[component]
fn TokenColors() -> Element {
    let colors = [
        ("Default", TokenColor::DEFAULT),
        ("Red", TokenColor::RED),
        ("Orange", TokenColor::ORANGE),
        ("Yellow", TokenColor::YELLOW),
        ("Green", TokenColor::GREEN),
        ("Teal", TokenColor::TEAL),
        ("Cyan", TokenColor::CYAN),
        ("Blue", TokenColor::BLUE),
        ("Purple", TokenColor::PURPLE),
        ("Pink", TokenColor::PINK),
        ("Gray", TokenColor::GRAY),
    ];
    rsx! {
        VStack { id: "token-colors", gap: SpacingStep::Ten, style: "width:100%;max-width:400px",
            for (caption, is_disabled) in [("Default", false), ("Disabled", true)] {
                VStack { key: "{caption}", gap: SpacingStep::Two,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{caption}" }
                    HStack { gap: SpacingStep::One, wrap: StackWrap::Wrap,
                        for (label, color) in colors.iter().cloned() { Token { key: "{label}", label, color, is_disabled } }
                    }
                }
            }
        }
    }
}

#[component]
fn TokenIcon() -> Element {
    rsx! {
        VStack { id: "token-icon", gap: SpacingStep::Four,
            Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Icons identify the token category" }
            HStack { gap: SpacingStep::Two, wrap: StackWrap::Wrap,
                for (label, color, icon) in [
                    ("Sarah Chen", TokenColor::BLUE, rsx! { CategoryIcon { path: "M15.75 6a3.75 3.75 0 1 1-7.5 0 3.75 3.75 0 0 1 7.5 0ZM4.501 20.118a7.5 7.5 0 0 1 14.998 0A17.933 17.933 0 0 1 12 21.75c-2.676 0-5.216-.584-7.499-1.632Z" } }),
                    ("Featured", TokenColor::YELLOW, rsx! { CategoryIcon { path: "M11.48 3.499a.562.562 0 0 1 1.04 0l2.125 5.111a.563.563 0 0 0 .475.345l5.518.442c.499.04.701.663.321.988l-4.204 3.602a.563.563 0 0 0-.182.557l1.285 5.385a.562.562 0 0 1-.84.61l-4.725-2.885a.562.562 0 0 0-.586 0L6.982 20.54a.562.562 0 0 1-.84-.61l1.285-5.386a.562.562 0 0 0-.182-.557l-4.204-3.602a.562.562 0 0 1 .321-.988l5.518-.442a.563.563 0 0 0 .475-.345L11.48 3.5Z" } }),
                    ("Design", TokenColor::PURPLE, rsx! { ShowcaseTagIcon {} }),
                    ("Verified", TokenColor::GREEN, rsx! { CategoryIcon { path: "M9 12.75 11.25 15 15 9.75m-3-7.036A11.959 11.959 0 0 1 3.598 6 11.99 11.99 0 0 0 3 9.749c0 5.592 3.824 10.29 9 11.623 5.176-1.332 9-6.03 9-11.622 0-1.31-.21-2.571-.598-3.751h-.152c-3.196 0-6.1-1.248-8.25-3.285Z" } }),
                ] { Token { key: "{label}", label, color, icon } }
            }
        }
    }
}

// Heroicons 2.2.0 outline artwork (MIT; see THIRD_PARTY_NOTICES.md).
#[component]
fn CategoryIcon(path: &'static str) -> Element {
    rsx! {
        Icon { size: IconSize::Small, color: "inherit", icon: rsx! {
            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
                path { stroke_linecap: "round", stroke_linejoin: "round", d: path }
            }
        } }
    }
}

#[component]
fn TokenEndContent() -> Element {
    rsx! {
        VStack { id: "token-end-content", gap: SpacingStep::Four,
            Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Trailing badges for counts or status" }
            HStack { gap: SpacingStep::Two, wrap: StackWrap::Wrap,
                Token { label: "Inbox", color: TokenColor::BLUE, end_content: rsx! { Badge { label: 12, variant: BadgeVariant::INFO } } }
                Token { label: "Reviews", color: TokenColor::PURPLE, end_content: rsx! { Badge { label: 3, variant: BadgeVariant::PURPLE } } }
                Token { label: "Resolved", color: TokenColor::GREEN, end_content: rsx! { Badge { label: "Done", variant: BadgeVariant::SUCCESS } } }
            }
        }
    }
}

#[component]
pub(super) fn TokenExamples() -> Element {
    let mut message = use_signal(|| "");
    rsx! {
        section { id: "token-examples", "data-astryx-theme": "neutral",
            h2 { "Token" }
            TokenShowcase {}
            h3 { "Token — Clickable" }
            TokenClickable {}
            h3 { "Token — Colors" }
            TokenColors {}
            h3 { "Token — End Content" }
            TokenEndContent {}
            h3 { "Token — Icon" }
            TokenIcon {}
            h3 { "Token — Removable" }
            TokenRemovable {}
            h3 { "Action and link contracts" }
            HStack { gap: SpacingStep::Two, wrap: StackWrap::Wrap,
                Token { id: "token-action", label: "Active", on_click: move |_| message.set("Activated"), on_remove: move |_| message.set("Removed"),
                    icon: rsx! { DemoIcon { path: TAG } }, end_content: rsx! { button { onclick: move |_| message.set("Nested"), "Count" } } }
                Token { id: "token-disabled", label: "Disabled", is_disabled: true, on_click: move |_| message.set("Unexpected"), on_remove: move |_| message.set("Unexpected") }
                Token { id: "token-link", label: "Destination", href: "#token-examples", on_click: move |_| message.set("Navigated"), on_remove: move |_| message.set("Removed link") }
            }
            output { id: "token-message", "{message}" }
            HStack { id: "token-sizes", gap: SpacingStep::Two, v_align: StackCrossAlignment::Center,
                Token { label: "Small", size: TokenSize::Small }
                Token { label: "Medium" }
                Token { label: "Large", size: TokenSize::Large }
            }
            HStack { id: "token-direction", dir: "rtl", gap: SpacingStep::Two, wrap: StackWrap::Wrap,
                for label in ["@alice", "C++", "example.com", "iPhone جديد"] {
                    Token { key: "{label}", label }
                }
                Token { id: "token-overflow", label: "A long label that does not fit", style: "max-width:96px",
                    on_click: |_| {}, on_remove: |_| {},
                }
                Token { id: "token-hidden", label: "Design", description: "View design details",
                    is_label_hidden: true, icon: rsx! { DemoIcon { path: TAG } }, on_click: |_| {},
                }
            }
        }
    }
}
