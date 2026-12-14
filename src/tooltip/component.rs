use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::use_tooltip::{TooltipHandle, use_standalone_tooltip, use_tooltip};
use crate::hooks::use_announce_rendered_text::use_announce_rendered_text;
use crate::{LayerPlacement, PopoverAlignment};

/// Which focus arrivals reveal the tooltip. Touch focus never counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TooltipFocusTrigger {
    /// Count focus on the anchor or within a focusable anchor.
    #[default]
    Auto,
    /// Also count focus within a nonfocusable anchor.
    Always,
    /// Do not reveal on focus.
    Never,
}

impl TooltipFocusTrigger {
    fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Always => "always",
            Self::Never => "never",
        }
    }
}

/// How a completed touch or pen tap affects the tooltip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TooltipTouchTrigger {
    /// Reveal only when the tap does not belong to an enabled action.
    #[default]
    Auto,
    /// Allow taps even on controls. Use for reveal-only actions.
    Tap,
    /// Never reveal by tapping.
    None,
}

impl TooltipTouchTrigger {
    fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Tap => "tap",
            Self::None => "none",
        }
    }
}

/// How to anchor the tooltip without changing the trigger's native semantics.
#[derive(Clone, PartialEq)]
pub enum TooltipAnchor {
    /// Render a focusable inline term when it has supplemental help.
    Text(String),
    /// Anchor to the first element rendered by these children.
    Children(Element),
    /// Bind to a caller-owned element by its DOM ID, without wrapping it.
    External(String),
}

/// Options for a short, noninteractive tooltip. Use InfoTip for pinned help
/// and HoverCard or Popover for interactive content.
#[derive(Clone, PartialEq)]
pub struct TooltipOptions {
    /// Logical placement relative to the anchor, above by default.
    pub placement: LayerPlacement,
    /// Alignment along the shared edge, centered by default.
    pub alignment: PopoverAlignment,
    /// Hover delay in milliseconds (defaults to 200).
    pub delay: u32,
    /// Hide delay in milliseconds (defaults to 0, with a short pointer bridge).
    pub hide_delay: u32,
    /// Focus reveal policy.
    pub focus_trigger: TooltipFocusTrigger,
    /// Touch and pen tap policy.
    pub touch_trigger: TooltipTouchTrigger,
    /// Whether implicit triggers can show the tooltip. Defaults to true.
    pub is_enabled: bool,
    /// Toggle the dashed underline. If absent, only inline text is decorated.
    pub has_hover_indication: Option<bool>,
    /// Open on mount in uncontrolled mode.
    pub is_default_open: bool,
    /// Caller-owned visibility. If provided, interactions only request changes.
    pub is_open: Option<bool>,
    /// Visibility notifications in uncontrolled mode; requests in controlled mode.
    pub on_open_change: Option<EventHandler<bool>>,
}

impl Default for TooltipOptions {
    fn default() -> Self {
        Self {
            placement: LayerPlacement::Above,
            alignment: PopoverAlignment::Center,
            delay: 200,
            hide_delay: 0,
            focus_trigger: TooltipFocusTrigger::Auto,
            touch_trigger: TooltipTouchTrigger::Auto,
            is_enabled: true,
            has_hover_indication: None,
            is_default_open: false,
            is_open: None,
            on_open_change: None,
        }
    }
}

/// Inline text with a hover- and keyboard-accessible plain-text description.
#[component]
pub fn Tooltip(
    /// Visible inline anchor text.
    text: String,
    /// Supplemental help, not an accessible name or interactive content.
    content: String,
    /// Draw a dashed underline to signal supplemental help, without changing keyboard access.
    #[props(default = true)]
    has_hover_indication: bool,
) -> Element {
    let content = if content.trim().is_empty() || content.trim() == text.trim() {
        None
    } else {
        Some(rsx! { "{content}" })
    };
    rsx! {
        TooltipWithOptions {
            anchor: TooltipAnchor::Text(text),
            options: TooltipOptions { has_hover_indication: Some(has_hover_indication), ..Default::default() },
            content,
        }
    }
}

impl TooltipProps {
    /// Default settings for the configurable or hook-driven tooltip.
    pub fn options() -> TooltipOptions {
        TooltipOptions::default()
    }

    /// Render rich help on a focusable inline term.
    pub fn inline(options: TooltipOptions, content: Element, text: String) -> Element {
        rsx! { TooltipWithOptions { anchor: TooltipAnchor::Text(text), options, content: Some(content) } }
    }

    /// Render rich help on a child trigger. The first rendered element is the anchor.
    pub fn wrap(options: TooltipOptions, content: Element, children: Element) -> Element {
        rsx! { TooltipWithOptions { anchor: TooltipAnchor::Children(children), options, content: Some(content) } }
    }

    /// Render rich help next to a trigger that remains owned by its caller.
    pub fn anchored(options: TooltipOptions, content: Element, id: String) -> Element {
        rsx! { TooltipWithOptions { anchor: TooltipAnchor::External(id), options, content: Some(content) } }
    }

    /// Create a controller for one caller-owned anchor and tooltip.
    pub fn use_tooltip(options: TooltipOptions) -> TooltipHandle {
        use_tooltip(options)
    }

    /// Reveal on focus anywhere within the trigger.
    pub const FOCUS_ALWAYS: TooltipFocusTrigger = TooltipFocusTrigger::Always;
    /// Never reveal on focus.
    pub const FOCUS_NEVER: TooltipFocusTrigger = TooltipFocusTrigger::Never;
    /// Let a completed tap reveal help even on a control.
    pub const TOUCH_TAP: TooltipTouchTrigger = TooltipTouchTrigger::Tap;
    /// Never reveal on touch.
    pub const TOUCH_NONE: TooltipTouchTrigger = TooltipTouchTrigger::None;
}

/// Configurable Tooltip with an inline, wrapped or externally owned anchor.
#[component]
pub fn TooltipWithOptions(
    /// The tooltip's positioning and interaction anchor.
    anchor: TooltipAnchor,
    /// Short, noninteractive help.
    #[props(!optional)]
    content: Option<Element>,
    /// Placement, triggers, and visibility settings.
    #[props(default)]
    options: TooltipOptions,
    /// Optional controller returned by the Tooltip hook.
    controller: Option<TooltipHandle>,
) -> Element {
    let fallback_id = use_hook(|| format!("astryx-tooltip-{}", current_scope_id().0));
    let id = controller
        .as_ref()
        .map(|handle| handle.described_by.clone())
        .unwrap_or(fallback_id);
    let host_id = format!("{id}-host");
    let is_text = matches!(anchor, TooltipAnchor::Text(_));
    let is_described = content.is_some() && (options.is_enabled || options.is_open == Some(true));
    let has_indication = is_described && options.has_hover_indication.unwrap_or(is_text);
    let is_hold_visible = use_signal(|| false);
    let announce =
        use_announce_rendered_text(format!("[id={id:?}]"), is_hold_visible(), String::new());
    let has_controller = controller.is_some();
    let mount = use_standalone_tooltip(
        id.clone(),
        controller,
        is_hold_visible,
        options.on_open_change,
    );
    let (trigger, external_id, wraps_element) = match anchor {
        TooltipAnchor::Text(text) => (
            Some(rsx! {
                span {
                    id: host_id,
                    class: "astryx-tooltip-text",
                    "data-hover-indication": has_indication.then_some("true"),
                    tabindex: is_described.then_some("0"),
                    "aria-describedby": is_described.then(|| id.clone()),
                    "{text}"
                }
            }),
            None,
            false,
        ),
        TooltipAnchor::Children(children) => (
            Some(rsx! {
                span {
                    id: host_id,
                    class: "astryx-tooltip-anchor",
                    "data-hover-indication": has_indication.then_some("true"),
                    {children}
                }
            }),
            None,
            true,
        ),
        TooltipAnchor::External(anchor_id) => {
            if anchor_id.is_empty() || anchor_id.chars().any(char::is_whitespace) {
                return VNode::empty();
            }
            (None, Some(anchor_id), false)
        }
    };

    rsx! {
        {trigger}
        if let Some(content) = content {
            span {
                id,
                class: "astryx-tooltip astryx-tooltip--component",
                role: "tooltip",
                popover: "manual",
                "data-tooltip-anchor": external_id,
                "data-tooltip-wraps-element": wraps_element.then_some("true"),
                "data-tooltip-indication": (!is_text && !wraps_element && has_indication).then_some("true"),
                "data-tooltip-enabled": options.is_enabled.to_string(),
                "data-tooltip-open": options.is_open.map(|value| value.to_string()),
                "data-tooltip-default-open": options.is_default_open.then_some("true"),
                "data-tooltip-focus": options.focus_trigger.as_str(),
                "data-tooltip-touch": options.touch_trigger.as_str(),
                "data-placement": options.placement.as_str(),
                "data-alignment": options.alignment.as_str(),
                "data-tooltip-delay": options.delay.to_string(),
                "data-tooltip-hide-delay": options.hide_delay.to_string(),
                onmounted: move |event: MountedEvent| {
                    if has_controller {
                        announce.call(event.clone());
                    }
                    mount.call(event);
                },
                {content}
            }
        }
    }
}
