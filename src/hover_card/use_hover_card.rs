#[cfg(target_arch = "wasm32")]
use std::cell::RefCell;
#[cfg(target_arch = "wasm32")]
use std::rc::Rc;

use dioxus::core::current_scope_id;
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use web_sys::Element as DomElement;

#[cfg(target_arch = "wasm32")]
use super::browser::Controller;
use crate::layer::layer_click_boundary;
#[cfg(target_arch = "wasm32")]
use crate::layer::use_layer_depth;
use crate::{LayerPlacement, PopoverAlignment};

pub(super) const DEFAULT_DELAY: u32 = 300;
pub(super) const DEFAULT_HIDE_DELAY: u32 = 200;

/// Which focus arrivals can reveal the preview.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HoverCardFocusTrigger {
    /// Count focus on the trigger, or within a trigger in the tab order.
    #[default]
    Auto,
    /// Count any focus within the trigger.
    Always,
    /// Do not reveal on focus.
    Never,
}

/// How a completed touch or pen tap affects the preview.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HoverCardTouchTrigger {
    /// Keep a working control's tap; reveal supplementary information otherwise.
    #[default]
    Auto,
    /// Always allow a tap to toggle the preview.
    Tap,
    /// Do not reveal on touch.
    None,
}

/// Options shared by the Hover Card component and its hook.
#[derive(Clone, PartialEq)]
pub struct HoverCardOptions {
    /// Logical placement relative to the trigger. Defaults to above.
    pub placement: LayerPlacement,
    /// Alignment on the cross axis. Defaults to center.
    pub alignment: PopoverAlignment,
    /// Mouse hover show delay in milliseconds. Defaults to 300.
    pub delay: u32,
    /// Pointer or focus exit delay in milliseconds. Defaults to 200.
    pub hide_delay: u32,
    /// Focus reveal policy.
    pub focus_trigger: HoverCardFocusTrigger,
    /// Touch reveal policy.
    pub touch_trigger: HoverCardTouchTrigger,
    /// Whether implicit triggers can open the card. Defaults to true.
    pub is_enabled: bool,
    /// Accessible name for a dialog; without a name the preview is a group.
    pub label: Option<String>,
    /// When supplied, visibility is owned by the caller.
    pub is_open: Option<bool>,
    /// Initial visibility in uncontrolled mode.
    pub is_default_open: bool,
    /// Reports visibility changes or requests dismissal in controlled mode.
    pub on_open_change: Option<EventHandler<bool>>,
}

impl Default for HoverCardOptions {
    fn default() -> Self {
        Self {
            placement: LayerPlacement::Above,
            alignment: PopoverAlignment::Center,
            delay: DEFAULT_DELAY,
            hide_delay: DEFAULT_HIDE_DELAY,
            focus_trigger: HoverCardFocusTrigger::Auto,
            touch_trigger: HoverCardTouchTrigger::Auto,
            is_enabled: true,
            label: None,
            is_open: None,
            is_default_open: false,
            on_open_change: None,
        }
    }
}

/// Optional notifications for actual visibility changes, including controlled updates.
/// Use [`HoverCardOptions::on_open_change`] for controlled dismissal requests.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct HoverCardEvents {
    /// Called after the surface becomes visible, including on initial open.
    pub on_show: Option<EventHandler<()>>,
    /// Called after the surface becomes hidden.
    pub on_hide: Option<EventHandler<()>>,
}

/// Per-surface overrides. Positioning always uses the hover card's CSS anchor.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HoverCardRenderProps {
    /// Override the hook's logical placement for this surface.
    pub placement: Option<LayerPlacement>,
    /// Override the hook's cross-axis alignment for this surface.
    pub alignment: Option<PopoverAlignment>,
    /// Additional classes on the themed surface.
    pub class: Option<String>,
    /// Extra inline CSS declarations for styling the surface, not positioning it.
    pub style: Option<String>,
}

/// Bind a caller-rendered trigger and surface to one preview.
#[derive(Clone)]
pub struct HoverCardHandle {
    /// Assign this ID to the trigger element.
    pub trigger_id: String,
    /// The surface ID, useful for caller-owned ARIA relationships.
    pub id: String,
    /// CSS anchor name (including `--`) for manually positioning the preview.
    pub anchor_id: String,
    /// Whether the card is currently requested open.
    pub is_open: bool,
    options: HoverCardOptions,
    mount: EventHandler<MountedEvent>,
    command: EventHandler<bool>,
}

impl HoverCardHandle {
    /// ID binding for a single element that both anchors and triggers the preview.
    pub fn r#ref(&self) -> &str {
        &self.trigger_id
    }

    /// ID binding for a separate positioning anchor, without interaction listeners.
    pub fn position_ref(&self) -> String {
        format!("{}-position", self.id)
    }

    /// ID binding for a separate hover, focus and touch trigger.
    /// Bind the anchor with [`Self::position_ref`] or set `anchor-name` manually
    /// using [`Self::anchor_id`].
    pub fn interaction_ref(&self) -> String {
        format!("{}-interaction", self.id)
    }

    /// ID to compose into the caller's `aria-describedby` ID list.
    pub fn described_by(&self) -> &str {
        &self.id
    }

    /// Show immediately regardless of trigger settings. Controlled visibility is unchanged.
    pub fn show(&self) {
        self.command.call(true);
    }

    /// Hide immediately, cancelling pending hover intent. Controlled visibility is unchanged.
    pub fn hide(&self) {
        self.command.call(false);
    }

    /// Render the anchored surface once alongside the trigger in a block context
    /// when possible. Supply supplementary content, not a required workflow.
    pub fn render_hover_card(&self, content: Element) -> Element {
        self.render_hover_card_with_props(content, HoverCardRenderProps::default())
    }

    /// Render rich content with per-surface placement, alignment or styling overrides.
    pub fn render_hover_card_with_props(
        &self,
        content: Element,
        props: HoverCardRenderProps,
    ) -> Element {
        self.render_surface(content, props, false)
    }

    pub(super) fn render_wrapped(&self, content: Element) -> Element {
        self.render_surface(content, HoverCardRenderProps::default(), true)
    }

    fn render_surface(
        &self,
        content: Element,
        props: HoverCardRenderProps,
        is_wrapped: bool,
    ) -> Element {
        let id = &self.id;
        let label = self
            .options
            .label
            .as_deref()
            .filter(|label| !label.trim().is_empty());
        let role = if label.is_some() { "dialog" } else { "group" };
        let placement = props.placement.unwrap_or(self.options.placement);
        let alignment = props.alignment.unwrap_or(self.options.alignment).as_str();
        let focus = match self.options.focus_trigger {
            HoverCardFocusTrigger::Auto => "auto",
            HoverCardFocusTrigger::Always => "always",
            HoverCardFocusTrigger::Never => "never",
        };
        let touch = match self.options.touch_trigger {
            HoverCardTouchTrigger::Auto => "auto",
            HoverCardTouchTrigger::Tap => "tap",
            HoverCardTouchTrigger::None => "none",
        };
        let mount = self.mount;
        let base_class = "astryx-popover astryx-hover-card";
        let class = match props.class.filter(|value| !value.trim().is_empty()) {
            Some(value) => format!("{base_class} {value}"),
            None => base_class.to_owned(),
        };
        let style = match props.style.filter(|value| !value.trim().is_empty()) {
            Some(value) => format!("{value};position-anchor:{}", self.anchor_id),
            None => format!("position-anchor:{}", self.anchor_id),
        };
        let surface = rsx! {
            div {
                id: id.clone(),
                class,
                popover: "manual", tabindex: -1,
                role, "aria-label": label,
                "data-open": self.is_open.to_string(),
                "data-placement": placement.as_str(),
                "data-alignment": alignment,
                "data-hover-focus": focus,
                "data-hover-touch": touch,
                "data-hover-enabled": self.options.is_enabled.to_string(),
                "data-hover-controlled": self.options.is_open.is_some().then_some("true"),
                "data-hover-delay": self.options.delay.to_string(),
                "data-hide-delay": self.options.hide_delay.to_string(),
                style,
                ..layer_click_boundary(&[]),
                {content}
            }
        };
        // Inert in server HTML so the parser never repairs a paragraph, heading
        // or link containing the card. Keep the marker stable while Layer's
        // source-owned resolver selects the actual surface's corrective host.
        rsx! {
            template {
                id: "{id}-host",
                "data-hover-anchor": self.trigger_id.clone(),
                "data-hover-wrapped": is_wrapped.then_some("true"),
                onmounted: move |event| mount.call(event),
                {surface}
            }
        }
    }
}

/// Build one supplementary preview per component without wrapping the trigger.
/// Bind a combined trigger with [`HoverCardHandle::trigger_id`], or bind both
/// [`HoverCardHandle::position_ref`] and [`HoverCardHandle::interaction_ref`].
/// Render the surface in the same renderer root as the trigger.
pub fn use_hover_card(options: HoverCardOptions) -> HoverCardHandle {
    use_hover_card_with_events(options, HoverCardEvents::default())
}

/// Build a supplementary preview with separate visibility notifications.
pub fn use_hover_card_with_events(
    options: HoverCardOptions,
    events: HoverCardEvents,
) -> HoverCardHandle {
    let id = use_hook(|| format!("astryx-hover-card-{}", current_scope_id().0));
    let trigger_id = format!("{id}-trigger");
    let mut local = use_signal(|| options.is_default_open);
    let is_open = options.is_open.unwrap_or_else(&*local);
    let controlled = options.is_open;
    let notify = options.on_open_change;
    let request = use_callback(move |next: bool| {
        if next == controlled.unwrap_or_else(|| *local.peek()) {
            return;
        }
        if controlled.is_none() {
            local.set(next);
        }
        if let Some(notify) = notify {
            notify.call(next);
        }
    });
    #[cfg(target_arch = "wasm32")]
    let (mount, command) = {
        let depth = use_layer_depth();
        let report = use_callback(move |is_visible: bool| {
            let handler = if is_visible {
                events.on_show
            } else {
                events.on_hide
            };
            if let Some(handler) = handler {
                handler.call(());
            }
        });
        let controller = use_hook(|| Rc::new(RefCell::new(None::<Rc<Controller>>)));
        let cleanup = controller.clone();
        use_drop(move || {
            let previous = cleanup.borrow_mut().take();
            drop(previous);
        });
        let mounted = controller.clone();
        let mount_id = id.clone();
        let mount = use_callback(move |event: MountedEvent| {
            let previous = mounted.borrow_mut().take();
            drop(previous);
            let Some(marker) = event.data().downcast::<DomElement>().cloned() else {
                return;
            };
            let controller =
                Controller::mount(marker, &mount_id, depth, request, report).map(Rc::new);
            *mounted.borrow_mut() = controller;
        });
        let configured = controller.clone();
        use_effect(use_reactive((&depth,), move |(depth,)| {
            if let Some(controller) = configured.borrow().as_ref() {
                controller.set_depth(depth);
            }
        }));
        let command = use_callback(move |next: bool| {
            if controlled.is_none() {
                let mounted = controller.borrow().clone();
                if !mounted.is_some_and(|controller| controller.command(next)) {
                    request.call(next);
                }
            }
        });
        (mount, command)
    };
    #[cfg(not(target_arch = "wasm32"))]
    let (mount, command) = {
        let _ = events;
        let mount = use_callback(|_: MountedEvent| {});
        let command = use_callback(move |next: bool| {
            if controlled.is_none() {
                request.call(next);
            }
        });
        (mount, command)
    };
    HoverCardHandle {
        trigger_id,
        anchor_id: format!("--{id}"),
        id,
        is_open,
        options,
        mount,
        command,
    }
}
