use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::{Badge, BadgeVariant};

/// Inline supplementary content above a chat composer, not a modal drawer.
#[component]
pub fn ChatComposerDrawer(
    children: Element,
    /// Enables disclosure, including when the count is zero.
    #[props(default)]
    count: Option<u32>,
    /// Default summary label and the subject of the disclosure's accessible name.
    #[props(default = "Items".to_owned())]
    label: String,
    /// Replaces the entire visual summary. Put actions in the composer's footer or send slots instead.
    #[props(default)]
    collapsed_summary: Option<Element>,
    /// Authoritative state when supplied; ignored without a count.
    #[props(default)]
    is_collapsed: Option<bool>,
    /// Initial uncontrolled state, expanded by default.
    #[props(default)]
    default_is_collapsed: bool,
    /// Requests the opposite of the current state when the user activates the toggle.
    #[props(default)]
    on_collapsed_change: Option<EventHandler<bool>>,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let mut internal = use_signal(|| default_is_collapsed);
    let can_collapse = count.is_some();
    let is_closed = can_collapse && is_collapsed.unwrap_or_else(|| *internal.read());
    let id = use_hook(|| format!("astryx-chat-composer-drawer-{}", current_scope_id().0));
    let toggle_label = if is_closed {
        format!("Expand {label}")
    } else {
        format!("Collapse {label}")
    };
    rsx! {
        div { class: format!("astryx-chat-composer-drawer {class}"), style, "data-collapsed": is_closed.then_some("true"), ..attributes,
            if let Some(count) = count {
                div { class: "astryx-chat-composer-drawer__toggle-row",
                    button { class: "astryx-chat-composer-drawer__toggle", r#type: "button", "aria-expanded": (!is_closed).to_string(),
                        "aria-controls": id.clone(), "aria-label": toggle_label,
                        onclick: move |_| {
                            if is_collapsed.is_none() { internal.set(!is_closed); }
                            if let Some(handler) = on_collapsed_change { handler.call(!is_closed); }
                        },
                        span { class: "astryx-chat-composer-drawer__grip", "aria-hidden": "true" }
                    }
                    // Keep caller markup outside the native button even if it contains an inert control.
                    div { class: "astryx-chat-composer-drawer__summary", "aria-hidden": "true", inert: true,
                        {collapsed_summary.unwrap_or_else(|| rsx! { Badge { label: count, variant: BadgeVariant::NEUTRAL } span { "{label}" } })}
                    }
                }
            }
            div { class: "astryx-chat-composer-drawer__region", id, inert: is_closed.then_some(true),
                div { class: "astryx-chat-composer-drawer__content", {children} }
            }
        }
    }
}
