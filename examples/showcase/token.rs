use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, BadgeVariant, Icon, IconSize, Text, TextColor, TextType, Token, TokenColor,
};

const ROW: &str = "display:flex;gap:var(--spacing-2);flex-wrap:wrap";

#[component]
fn DemoIcon(path: &'static str) -> Element {
    rsx! { Icon { size: IconSize::Small, icon: rsx! {
        svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", path { d: path } }
    } } }
}

#[component]
fn RemovableTokens() -> Element {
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
        h3 { "Token — Removable" }
        for (group_index, (group, items)) in groups.into_iter().enumerate() {
            div { key: "{group}",
                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{group}" }
                div { style: ROW,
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
        button { r#type: "button", disabled: last_removed.is_none(), onclick: move |_| {
            if let Some((group_index, item_index, _)) = removed.write().pop() {
                is_present.write()[group_index][item_index] = true;
            }
        }, "Undo last removal" }
        output {
            if let Some((_, _, label)) = last_removed { "Last removed: {label}." }
        }
    }
}

#[component]
fn ClickableTokens() -> Element {
    let mut selection = use_signal(|| None::<(&'static str, &'static str)>);
    rsx! {
        h3 { "Token — Clickable" }
        Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Click a token to view details" }
        div { style: ROW,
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

#[component]
pub(super) fn TokenExamples() -> Element {
    const TAG: &str = "M3 4h9l9 9-8 8-10-10Zm5 3h.01";
    let mut message = use_signal(|| "");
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
        section { id: "token-examples", "data-astryx-theme": "neutral",
            h2 { "Token" }
            h3 { "Showcase" }
            div { style: ROW,
                Token { label: "Default" }
                Token { label: "Removable", color: TokenColor::BLUE, on_remove: |_| {} }
                Token { label: "Design", color: TokenColor::PURPLE, icon: rsx! { DemoIcon { path: TAG } } }
            }
            h3 { "Colors" }
            for is_disabled in [false, true] {
                div { key: "{is_disabled}", style: ROW,
                    for (label, color) in colors.iter().cloned() { Token { key: "{label}", label, color, is_disabled } }
                }
            }
            h3 { "Icons" }
            div { style: ROW,
                for (label, color, path) in [
                    ("Sarah Chen", TokenColor::BLUE, "M4 21v-2a8 8 0 0 1 16 0v2M16 7a4 4 0 1 1-8 0 4 4 0 0 1 8 0Z"),
                    ("Featured", TokenColor::YELLOW, "m12 2 3 7 8 1-6 5 2 8-7-4-7 4 2-8-6-5 8-1Z"),
                    ("Design", TokenColor::PURPLE, TAG),
                    ("Verified", TokenColor::GREEN, "m12 2 8 4v5c0 5-3 8-8 11-5-3-8-6-8-11V6Zm-4 10 3 3 5-5"),
                ] { Token { key: "{label}", label, color, icon: rsx! { DemoIcon { path } } } }
            }
            h3 { "End content" }
            div { style: ROW,
                Token { label: "Inbox", color: TokenColor::BLUE, end_content: rsx! { Badge { label: 12, variant: BadgeVariant::INFO } } }
                Token { label: "Reviews", color: TokenColor::PURPLE, end_content: rsx! { Badge { label: 3, variant: BadgeVariant::PURPLE } } }
                Token { label: "Resolved", color: TokenColor::GREEN, end_content: rsx! { Badge { label: "Done", variant: BadgeVariant::SUCCESS } } }
            }
            RemovableTokens {}
            ClickableTokens {}
            h3 { "Action and link contracts" }
            div { style: ROW,
                Token { id: "token-action", label: "Active", on_click: move |_| message.set("Activated"), on_remove: move |_| message.set("Removed"),
                    icon: rsx! { DemoIcon { path: TAG } }, end_content: rsx! { button { onclick: move |_| message.set("Nested"), "Count" } } }
                Token { id: "token-disabled", label: "Disabled", is_disabled: true, on_click: move |_| message.set("Unexpected"), on_remove: move |_| message.set("Unexpected") }
                Token { id: "token-link", label: "Destination", href: "#token-examples", on_click: move |_| message.set("Navigated"), on_remove: move |_| message.set("Removed link") }
            }
            output { id: "token-message", "{message}" }
        }
    }
}
