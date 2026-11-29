use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::{LayerPlacement, PopoverAlignment};

pub(super) const DEFAULT_DELAY: u32 = 300;
pub(super) const DEFAULT_HIDE_DELAY: u32 = 200;

const CONTROLLER: &str = concat!(
    include_str!("../utils/trigger_focus.js"),
    "\n",
    include_str!("../layer/gesture_counter.js"),
    "\n",
    include_str!("../layer/use_touch_trigger.js"),
    "\n",
    include_str!("hover_card.js"),
);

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

/// Bind a caller-rendered trigger and surface to one preview.
pub struct HoverCardHandle {
    /// Assign this ID to the trigger element.
    pub trigger_id: String,
    /// The surface ID, useful for caller-owned ARIA relationships.
    pub id: String,
    /// Whether the card is currently requested open.
    pub is_open: bool,
    options: HoverCardOptions,
    mount: EventHandler<MountedEvent>,
}

impl HoverCardHandle {
    /// Render the anchored surface once alongside the trigger in a block context
    /// when possible. Supply supplementary content, not a required workflow.
    pub fn render_hover_card(&self, content: Element) -> Element {
        self.render_surface(content, false)
    }

    pub(super) fn render_wrapped(&self, content: Element) -> Element {
        self.render_surface(content, true)
    }

    fn render_surface(&self, content: Element, is_wrapped: bool) -> Element {
        let id = &self.id;
        let label = self
            .options
            .label
            .as_deref()
            .filter(|label| !label.trim().is_empty());
        let role = if label.is_some() { "dialog" } else { "group" };
        let alignment = match self.options.alignment {
            PopoverAlignment::Start => "start",
            PopoverAlignment::Center => "center",
            PopoverAlignment::End => "end",
        };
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
        let surface = rsx! {
            div {
                id: id.clone(),
                class: "astryx-popover astryx-hover-card",
                popover: "manual", tabindex: -1,
                role, "aria-label": label,
                "data-open": self.is_open.to_string(),
                "data-placement": self.options.placement.as_str(),
                "data-alignment": alignment,
                "data-hover-focus": focus,
                "data-hover-touch": touch,
                "data-hover-enabled": self.options.is_enabled.to_string(),
                "data-hover-controlled": self.options.is_open.is_some().then_some("true"),
                "data-hover-delay": self.options.delay.to_string(),
                "data-hide-delay": self.options.hide_delay.to_string(),
                style: "position-anchor:--{id}",
                {content}
            }
        };
        // Inert in server HTML so the parser never repairs a paragraph, heading
        // or link containing the card. Keep the marker stable when moving the
        // actual mounted node within the renderer root (for delegated events).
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
/// Apply [`HoverCardHandle::trigger_id`] and call
/// [`HoverCardHandle::render_hover_card`] in the same renderer root.
pub fn use_hover_card(options: HoverCardOptions) -> HoverCardHandle {
    let id = use_hook(|| format!("astryx-hover-card-{}", current_scope_id().0));
    let trigger_id = format!("{id}-trigger");
    let mut local = use_signal(|| options.is_default_open);
    let is_open = options.is_open.unwrap_or_else(|| local());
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
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let mount_id = id.clone();
    let mount = use_callback(move |_: MountedEvent| {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
        let mut eval = document::eval(CONTROLLER);
        let _ = eval.send(mount_id.clone());
        controller.set(Some(eval));
        spawn(async move {
            while let Ok(next) = eval.recv::<bool>().await {
                request.call(next);
            }
        });
    });
    HoverCardHandle {
        trigger_id,
        id,
        is_open,
        options,
        mount,
    }
}
