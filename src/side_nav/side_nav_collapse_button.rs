use dioxus::prelude::*;

use super::side_nav_collapse_context::use_side_nav_collapse;
use super::{SideNavCollapseHandle, SideNavCollapsibleConfig};
use crate::i18n::use_message;
use crate::{Button, ButtonSize, ButtonVariant, Icon, IconSize, use_app_shell_mobile};

/// Caller-owned collapse state shared by an external toggle and its rail.
#[derive(Clone, Copy, PartialEq)]
pub struct SideNavControlledCollapsible {
    /// Whether the rail is currently collapsed.
    pub is_collapsed: bool,
    /// Requests the next state without updating the rail directly.
    pub on_collapsed_change: EventHandler<bool>,
}

impl SideNavControlledCollapsible {
    /// Add optional rail settings to the binding before passing it to both components.
    pub fn with_options(
        self,
        configure: impl FnOnce(&mut SideNavCollapsibleConfig),
    ) -> SideNavCollapsibleConfig {
        let mut config = self.into();
        configure(&mut config);
        config
    }
}

/// Icon-only ghost button for toggling a navigation rail.
///
/// Inside a `SideNav`, omit `collapsible` to read its context. Outside, pass
/// the same controlled configuration as the rail. The button does not render
/// without a collapse binding or in an AppShell mobile scope.
#[component]
pub fn SideNavCollapseButton(
    /// External controlled state. Default and built-in button settings apply only to the rail.
    #[props(default, into)]
    collapsible: Option<SideNavCollapsibleConfig>,
    /// Deprecated imperative alternative: pass the same `handle_ref` signal to the rail.
    /// Prefer sharing a controlled `collapsible` configuration instead.
    #[props(default)]
    handle_ref: Option<Signal<Option<SideNavCollapseHandle>>>,
    /// Overrides the accessible action name; it does not produce visible text.
    #[props(default)]
    label: Option<String>,
    #[props(default)] size: Option<ButtonSize>,
    /// Replaces the chevron glyph only; it does not change the accessible name.
    #[props(default)]
    children: Option<Element>,
    #[props(default)] class: String,
    #[props(default)] style: String,
    #[props(default)] onclick: Option<EventHandler<MouseEvent>>,
    #[props(default)] onmounted: EventHandler<MountedEvent>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let mobile = use_app_shell_mobile();
    let inherited = use_side_nav_collapse();
    let state = match (collapsible, handle_ref) {
        (Some(config), _) => config.controlled_binding(),
        (None, Some(handle)) => handle(),
        (None, None) => inherited,
    };
    let Some(state) = state.filter(|_| !mobile.is_mobile) else {
        return VNode::empty();
    };
    let SideNavControlledCollapsible {
        is_collapsed,
        on_collapsed_change,
    } = state;
    let (message_key, english_label) = if is_collapsed {
        (
            "@astryx.sideNavCollapseButton.expandSidebar",
            "Expand sidebar",
        )
    } else {
        (
            "@astryx.sideNavCollapseButton.collapseSidebar",
            "Collapse sidebar",
        )
    };
    let label = label.unwrap_or_else(|| {
        let translated = use_message(message_key, english_label);
        if translated.trim().is_empty() {
            english_label.to_owned()
        } else {
            translated
        }
    });
    let icon = children.unwrap_or_else(|| rsx! {
        span { class: "astryx-side-nav-collapse-button__mirror", "aria-hidden": "true",
            Icon { class: "astryx-side-nav-collapse-button__chevron", size: IconSize::Small,
                icon: rsx! {
                    svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round",
                        path { d: "M15 19l-7-7 7-7" }
                    }
                },
            }
        }
    });
    let mut attributes = attributes;
    attributes.retain(|attribute| attribute.name != "data-collapsed");
    if is_collapsed {
        attributes.push(Attribute::new("data-collapsed", "true", None, false));
    }
    rsx! {
        Button { label, size, class: "astryx-side-nav-collapse-button {class}", style,
            variant: ButtonVariant::Ghost, is_icon_only: true, icon, onmounted,
            onclick: move |event: MouseEvent| {
                if let Some(handler) = onclick { handler.call(event.clone()); }
                if event.default_action_enabled() { on_collapsed_change.call(!is_collapsed); }
            },
            attributes,
        }
    }
}
