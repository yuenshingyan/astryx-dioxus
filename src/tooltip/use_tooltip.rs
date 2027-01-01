// Adapted from Astryx Tooltip/useTooltip. See THIRD_PARTY_NOTICES.md.

#[cfg(target_arch = "wasm32")]
use std::cell::RefCell;
#[cfg(target_arch = "wasm32")]
use std::rc::{Rc, Weak};
use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::prelude::*;

use super::component::{TooltipAnchor, TooltipOptions, TooltipWithOptions};
#[cfg(target_arch = "wasm32")]
use super::standalone::{Command, Standalone};
pub(crate) use crate::text::truncation_tooltip::use_truncation_tooltip;
use crate::{LayerPlacement, PopoverAlignment};

/// One caller-owned trigger and tooltip, with optional programmatic control.
///
/// Use brief labels for icon buttons, truncated text, abbreviations, and compact
/// controls. Keep an independent accessible name on controls. Tooltip content
/// must not contain actions or links: use Popover or HoverCard instead. Prefer
/// Tooltip for ordinary wrapping and InfoTip for an information-icon pattern.
#[derive(Clone, PartialEq)]
pub struct TooltipHandle {
    /// Combined positioning/interaction binding: assign this DOM ID to the trigger.
    /// This is the ID-based Dioxus equivalent of the upstream combined `ref`.
    pub trigger_id: String,
    /// CSS anchor name used while the tooltip is visible.
    pub anchor_id: String,
    /// Tooltip ID to compose into the trigger's `aria-describedby`.
    /// Toggle triggers also use this for `aria-controls`.
    pub described_by: String,
    #[cfg(target_arch = "wasm32")]
    controller: Signal<Option<Weak<Standalone>>>,
    options: TooltipOptions,
}

impl TooltipHandle {
    /// Render short noninteractive help as a sibling of the caller-owned trigger.
    pub fn render_tooltip(&self, content: Element) -> Element {
        rsx! {
            TooltipWithOptions {
                anchor: TooltipAnchor::External(self.trigger_id.clone()),
                options: self.options.clone(),
                controller: self.clone(),
                content: Some(content),
            }
        }
    }

    /// Render with per-surface placement/alignment overrides, never custom positioning.
    /// No positioning opt-out is accepted; the surface always remains anchored.
    pub fn render_tooltip_with_options(
        &self,
        content: Element,
        options: TooltipRenderOptions,
    ) -> Element {
        let mut handle = self.clone();
        if let Some(placement) = options.placement {
            handle.options.placement = placement;
        }
        if let Some(alignment) = options.alignment {
            handle.options.alignment = alignment;
        }
        handle.render_tooltip(content)
    }

    /// Hold open until dismissed or hidden. In controlled mode, request opening.
    pub fn show(&self) {
        #[cfg(target_arch = "wasm32")]
        if let Some(controller) = self.controller.peek().as_ref().and_then(Weak::upgrade) {
            controller.command(Command::Show);
        }
    }

    /// Close or, in controlled mode, request closing.
    pub fn hide(&self) {
        #[cfg(target_arch = "wasm32")]
        if let Some(controller) = self.controller.peek().as_ref().and_then(Weak::upgrade) {
            controller.command(Command::Hide);
        }
    }
}

/// Per-render positioning overrides. Custom positioning is intentionally excluded.
///
/// ```compile_fail
/// use astryx_dioxus::TooltipRenderOptions;
/// let options = TooltipRenderOptions {
///     positioning: false,
///     ..Default::default()
/// };
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TooltipRenderOptions {
    /// Override the hook's placement for this surface.
    pub placement: Option<LayerPlacement>,
    /// Override the hook's alignment for this surface.
    pub alignment: Option<PopoverAlignment>,
}

/// Set up one tooltip around a caller-rendered trigger and sibling surface.
/// Existing description IDs are preserved by the mounted bridge. Callers can
/// also compose `described_by` declaratively (including during SSR).
///
/// IDs are stable for the mounted hook and unique within this running instance.
/// The process-local allocator does not guarantee matching server/client IDs
/// during hydration or across independently loaded application instances.
pub fn use_tooltip(options: TooltipOptions) -> TooltipHandle {
    static NEXT_ID: AtomicUsize = AtomicUsize::new(0);
    // Allocate once per hook, not per scope: sibling calls can share a scope.
    let instance_id = use_hook(|| NEXT_ID.fetch_add(1, Ordering::Relaxed));
    let described_by = format!("astryx-tooltip-hook-{instance_id}");
    TooltipHandle {
        trigger_id: format!("astryx-tooltip-trigger-{instance_id}"),
        anchor_id: format!("--{described_by}"),
        described_by,
        #[cfg(target_arch = "wasm32")]
        controller: use_signal(|| None),
        options,
    }
}

pub(super) fn use_standalone_tooltip(
    id: String,
    handle: Option<TooltipHandle>,
    is_hold_visible: Signal<bool>,
    on_open_change: Option<EventHandler<bool>>,
) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    {
        let mut is_hold_visible = is_hold_visible;
        let controller = use_hook(|| Rc::new(RefCell::new(None::<Rc<Standalone>>)));
        let cleanup = controller.clone();
        use_drop(move || drop(cleanup.borrow_mut().take()));
        let report = use_callback(move |is_open| {
            if let Some(handler) = on_open_change {
                handler.call(is_open);
            }
        });
        let external = handle.map(|handle| handle.controller);
        EventHandler::new(move |_| {
            drop(controller.borrow_mut().take());
            if *is_hold_visible.peek() {
                is_hold_visible.set(false);
            }
            let mounted = Standalone::mount(
                &id,
                move |open| report.call(open),
                move |held| {
                    let mut signal = is_hold_visible;
                    signal.set(held);
                },
            )
            .map(Rc::new);
            if let Some(mut external) = external {
                external.set(mounted.as_ref().map(Rc::downgrade));
            }
            *controller.borrow_mut() = mounted;
        })
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (id, handle, is_hold_visible, on_open_change);
        EventHandler::new(|_| {})
    }
}

/// Existing Button and Link may render this sibling for an explicit String
/// tooltip. Compose `{id}-tooltip` into aria-describedby unless it repeats the
/// accessible name; the DOM bridge preserves caller descriptions and reconciles
/// actual rendered names on mount. This is not the public Tooltip component.
pub(crate) fn tooltip_element(id: &str, tooltip: Option<&str>) -> Element {
    rsx! {
        if let Some(tooltip) = tooltip {
            div {
                id: format!("{id}-tooltip"),
                class: "astryx-tooltip astryx-button-tooltip",
                role: "tooltip",
                popover: "manual",
                "{tooltip}"
            }
        }
    }
}
