use dioxus::prelude::*;

use astryx_dioxus::{
    Card, InteractiveRole, Popover, SizeValue, SpacingStep, StackCrossAlignment, Text, VStack,
    use_interactive_role,
};

const TILE_STYLE: &str = "display:block;box-sizing:border-box;width:100%;padding:var(--spacing-3);border:0;border-radius:inherit;background:transparent;font:inherit;text-align:start";

#[component]
pub fn UseInteractiveRoleHookUsage() -> Element {
    let mut actions = use_signal(|| 0);
    rsx! {
        section { id: "use-interactive-role-examples",
            h2 { id: "interactive-role-details", "useInteractiveRole — One Tile, Four Roles" }
            VStack { gap: SpacingStep::Three, h_align: StackCrossAlignment::Center,
                Tile { id: "interactive-role-link", href: "#interactive-role-details",
                    "Renders as a link"
                }
                Tile { id: "interactive-role-action", on_click: move |_| actions += 1,
                    "Renders as a button"
                }
                Popover { label: "Tile details",
                    content: rsx! {
                        Card { padding: SpacingStep::Three,
                            Text { "Opened through the tile's context role" }
                        }
                    },
                    Tile { id: "interactive-role-trigger", "Trigger via context" }
                }
                Tile { id: "interactive-role-inert", "Plain content" }
                output { id: "interactive-role-actions", "Actions: {actions}" }
            }
        }
    }
}

#[component]
fn Tile(
    id: &'static str,
    href: Option<&'static str>,
    on_click: Option<EventHandler<MouseEvent>>,
    children: Element,
) -> Element {
    let role = use_interactive_role(href.is_some(), on_click.is_some(), false);
    let body = rsx! { Text { {children} } };
    let activate = move |event| {
        if let Some(on_click) = on_click {
            on_click.call(event);
        }
    };
    let surface = match role {
        InteractiveRole::Link => rsx! {
            a { id, href, style: TILE_STYLE, onclick: activate, {body} }
        },
        InteractiveRole::Button => rsx! {
            button { id, r#type: "button", style: TILE_STYLE, onclick: activate, {body} }
        },
        InteractiveRole::Inert => rsx! {
            span { id, style: TILE_STYLE, {body} }
        },
    };
    // Keeping the block Card outside the control permits the same phrasing
    // content in each branch, including inside a native button.
    rsx! { Card { width: SizeValue::from(200), padding: SpacingStep::Zero, {surface} } }
}
