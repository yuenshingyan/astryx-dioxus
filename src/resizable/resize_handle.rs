use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::throw_val;
#[cfg(target_arch = "wasm32")]
use web_sys::Element as DomElement;

use super::ResizableRegion;
#[cfg(target_arch = "wasm32")]
use super::resizable_pane::PaneSlot;
#[cfg(target_arch = "wasm32")]
use crate::motion::projection::project;

use super::resize_gesture::{Drag, DragStart, InertPanel, is_rtl};
use crate::i18n::use_message;
use crate::utils::dev_warning::dev_warn;

/// Axis along which the controlled region grows.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ResizeDirection {
    /// Resize along the inline axis.
    #[default]
    Horizontal,
    /// Resize along the block axis.
    Vertical,
}

/// Splitter placement relative to the controlled panel.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ResizeHandlePosition {
    /// Participate in flex layout between panels.
    #[default]
    Inline,
    /// Sit absolutely at the end edge inside a positioned, clipping panel.
    Overlay,
}

/// Logical grip offset; the invisible grab zone remains centered.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum ResizePillPlacement {
    /// Offset toward the logical start.
    Start,
    /// Offset toward the logical end.
    End,
    /// Center on the splitter.
    Center,
    /// Offset toward the controlled panel when expanded, away when collapsed.
    #[default]
    Auto,
}

/// A splitter for a caller-sized region with finite pixel bounds.
#[component]
pub fn ResizeHandle(
    /// Accessible name of the splitter.
    #[props(default = "Resize handle".to_owned())]
    label: String,
    /// ID of the region controlled by the splitter.
    controls: String,
    /// Region size in pixels.
    value: u32,
    min: u32,
    max: u32,
    on_resize: EventHandler<u32>,
    #[props(default)] direction: ResizeDirection,
    /// Reverse which physical arrow grows the panel.
    #[props(default)]
    is_reversed: bool,
    /// Force right-to-left mirroring on the horizontal axis.
    #[props(default)]
    is_rtl: bool,
    #[props(default)] is_disabled: bool,
    #[props(default)] has_divider: bool,
    #[props(default = true)] is_always_visible: bool,
    #[props(default)] children: Option<Element>,
) -> Element {
    let default_label = use_message("@astryx.resizable.handle.label", "Resize handle");
    let label = if label == "Resize handle" {
        default_label
    } else {
        label
    };
    let source = HandleRegion::Controlled {
        value,
        min,
        max,
        on_resize,
    };
    let appearance = Appearance {
        direction,
        is_reversed,
        is_rtl,
        is_disabled,
        has_divider,
        is_always_visible,
        position: ResizeHandlePosition::Inline,
        pill_placement: ResizePillPlacement::Auto,
    };
    rsx! { ResizeSeparator { source, label, controls: Some(controls), appearance, children } }
}

/// A splitter with overlay and grip placement options, connected to a reactive region.
/// The handle's direction must match the region's direction.
#[component]
pub fn ResizeHandleWithOptions(
    /// ID of the controlled panel or, for overlays, its separate content element.
    #[props(default, into)]
    controls: Option<String>,
    /// Region returned by `use_resizable`. Without a region the handle is decorative only.
    #[props(default)]
    resizable: Option<ResizableRegion>,
    /// Accessible name; defaults to the translated “Resize handle”.
    #[props(default, into)]
    label: Option<String>,
    #[props(default)] direction: ResizeDirection,
    #[props(default)] position: ResizeHandlePosition,
    #[props(default)] pill_placement: ResizePillPlacement,
    #[props(default)] is_reversed: bool,
    #[props(default)] is_rtl: bool,
    #[props(default)] is_disabled: bool,
    #[props(default)] has_divider: bool,
    #[props(default = true)] is_always_visible: bool,
    #[props(default)] children: Option<Element>,
) -> Element {
    let default_label = use_message("@astryx.resizable.handle.label", "Resize handle");
    let source = HandleRegion::Reactive(resizable);
    let appearance = Appearance {
        direction,
        is_reversed,
        is_rtl,
        is_disabled,
        has_divider,
        is_always_visible,
        position,
        pill_placement,
    };
    rsx! { ResizeSeparator { source, label: label.unwrap_or(default_label), controls, appearance, children } }
}

#[derive(Clone, Copy, PartialEq)]
enum HandleRegion {
    Controlled {
        value: u32,
        min: u32,
        max: u32,
        on_resize: EventHandler<u32>,
    },
    Reactive(Option<ResizableRegion>),
}

#[derive(Clone, Copy, PartialEq)]
struct Appearance {
    direction: ResizeDirection,
    position: ResizeHandlePosition,
    pill_placement: ResizePillPlacement,
    is_reversed: bool,
    is_rtl: bool,
    is_disabled: bool,
    has_divider: bool,
    is_always_visible: bool,
}

struct HandleValues {
    size: f64,
    min: f64,
    aria_max: f64,
    is_collapsed: bool,
    is_collapsible: bool,
}

enum SeparatorAction {
    Start,
    End,
    Toggle,
    Step { is_growing: bool, is_shifted: bool },
}

impl HandleRegion {
    fn values(self) -> Option<HandleValues> {
        match self {
            Self::Controlled {
                value, min, max, ..
            } if min <= max => Some(HandleValues {
                size: f64::from(value.clamp(min, max)),
                min: f64::from(min),
                aria_max: f64::from(max),
                is_collapsed: false,
                is_collapsible: false,
            }),
            Self::Reactive(Some(region)) => Some(region.with_state(|state| {
                HandleValues {
                    size: state.size,
                    min: state.min,
                    aria_max: state
                        .max
                        .unwrap_or_else(|| state.basis.max(state.min).max(state.size)),
                    is_collapsed: state.is_collapsed,
                    is_collapsible: state.collapsible,
                }
            })),
            _ => None,
        }
    }

    fn matches_direction(self, direction: ResizeDirection) -> bool {
        match self {
            Self::Reactive(Some(region)) => region.with_state(|state| state.direction == direction),
            _ => true,
        }
    }

    fn resize_controlled(self, target: f64) {
        if let Self::Controlled {
            value,
            min,
            max,
            on_resize,
        } = self
            && min <= max
        {
            let next = target.round().clamp(f64::from(min), f64::from(max)) as u32;
            if next != value.clamp(min, max) {
                on_resize.call(next);
            }
        }
    }

    fn arrow(self, grows: bool, shifted: bool, value: f64) {
        match self {
            Self::Reactive(Some(region)) => region.arrow(grows, shifted),
            _ => {
                let step = if shifted { 50.0 } else { 10.0 };
                self.resize_controlled(value + if grows { step } else { -step });
            }
        }
    }

    fn jump(self, is_end: bool) {
        match self {
            Self::Reactive(Some(region)) => region.jump(is_end),
            Self::Controlled { min, max, .. } => {
                self.resize_controlled(f64::from(if is_end { max } else { min }))
            }
            Self::Reactive(None) => {}
        }
    }

    fn toggle(self) {
        if let Self::Reactive(Some(region)) = self {
            if region.is_collapsed() {
                region.expand();
            } else {
                region.collapse();
            }
        }
    }

    fn drag(self, active: &Drag, event: &PointerEvent, is_release: bool) {
        let Some(target) = active.target_size(event) else {
            #[cfg(target_arch = "wasm32")]
            if is_release && active.is_motion_caught() {
                if let Self::Reactive(Some(region)) = self
                    && active.start.was_collapsed
                    && region.with_state(|state| active.start.size >= state.threshold)
                {
                    active.prepare_change(
                        event,
                        Some(region.with_state(|state| state.snap(state.min))),
                    );
                    region.reopen_held();
                } else {
                    active.resume_motion();
                }
            }
            return;
        };
        #[cfg(target_arch = "wasm32")]
        {
            let is_held_closing = active.is_motion_caught()
                && active.start.was_collapsed
                && matches!(self,Self::Reactive(Some(region)) if region.is_collapsed() && region.with_state(|state|target<state.min));
            if is_held_closing {
                active.hold_motion(target);
                if is_release {
                    let Self::Reactive(Some(region)) = self else {
                        return;
                    };
                    let projected = project(target, active.release_velocity(event));
                    if region.with_state(|state| target.min(projected) < state.threshold) {
                        active.resume_motion();
                    } else {
                        active.prepare_change(
                            event,
                            Some(region.with_state(|state| state.snap(state.min))),
                        );
                        region.reopen_held();
                    }
                }
                return;
            }
            let expected_size = if is_release {
                match self {
                    Self::Reactive(Some(region)) => Some(region.with_state(|state| {
                        state.release_size(target, active.start.was_collapsed)
                    })),
                    Self::Controlled { min, max, .. } if min <= max => {
                        Some(target.round().clamp(f64::from(min), f64::from(max)))
                    }
                    _ => None,
                }
            } else {
                None
            };
            active.prepare_change(event, expected_size);
        }
        match self {
            Self::Reactive(Some(region)) => region.drag(
                target,
                active.start.size,
                active.start.was_collapsed,
                is_release,
            ),
            _ => self.resize_controlled(target),
        }
    }
}

#[component]
fn ResizeSeparator(
    source: HandleRegion,
    label: String,
    controls: Option<String>,
    appearance: Appearance,
    children: Option<Element>,
) -> Element {
    let mut node = use_signal(|| None::<MountedEvent>);
    let mut drag = use_signal(|| None::<Drag>);
    let mut inert_panel = use_signal(|| None::<InertPanel>);
    let values = source.values();
    let matches_direction = source.matches_direction(appearance.direction);
    let has_bounds = values.is_some();
    let is_collapsed = values.as_ref().is_some_and(|values| values.is_collapsed);
    let is_collapsible = values.as_ref().is_some_and(|values| values.is_collapsible);
    let size = values.as_ref().map_or(0.0, |values| values.size);
    let is_overlay = appearance.position == ResizeHandlePosition::Overlay;
    let is_horizontal = appearance.direction == ResizeDirection::Horizontal;
    let is_disabled = appearance.is_disabled
        || !matches_direction
        || matches!(source, HandleRegion::Controlled { .. }) && !has_bounds;
    let can_resize = has_bounds && !is_disabled;
    #[cfg(target_arch = "wasm32")]
    let motion_epoch = use_signal(|| 0_u64);
    #[cfg(target_arch = "wasm32")]
    let motion = use_hook(move || {
        PaneSlot::new(
            move || {
                let mut epoch = motion_epoch;
                let next = epoch.peek().wrapping_add(1);
                epoch.set(next);
            },
            move || {
                let mut drag = drag;
                if drag.peek().is_some() {
                    drag.set(None);
                }
            },
        )
    });
    #[cfg(target_arch = "wasm32")]
    {
        let motion_owner = (
            controls.clone(),
            match source {
                HandleRegion::Reactive(region) => region,
                _ => None,
            },
            can_resize,
            appearance.direction,
            appearance.is_reversed,
            appearance.is_rtl,
            is_overlay,
        );
        let attach_motion = motion.clone();
        use_effect(use_reactive(
            &motion_owner,
            move |(controls, _, can_resize, direction, is_reversed, _, is_overlay)| {
                let mounted = node.read();
                let data = mounted.as_ref().map(|event| event.data());
                let handle = data.as_ref().and_then(|data| data.downcast::<DomElement>());
                attach_motion
                    .attach(
                        if can_resize { handle } else { None },
                        controls.as_deref(),
                        direction,
                        is_reversed,
                        is_overlay,
                    )
                    .unwrap_or_else(|error| throw_val(error));
            },
        ));
        let committed_motion = motion.clone();
        use_effect(use_reactive(
            &(size, is_collapsed, *motion_epoch.read()),
            move |(size, _, _)| {
                committed_motion
                    .committed(size)
                    .unwrap_or_else(|error| throw_val(error));
            },
        ));
    }
    let collapsed_text = use_message("@astryx.resizable.collapsed", "Collapsed");

    if cfg!(debug_assertions) {
        use_effect(use_reactive(&matches_direction, move |matches_direction| {
            if !matches_direction {
                dev_warn(
                    "ResizeHandle",
                    "direction must match the use_resizable region axis.",
                );
            }
        }));
    }

    let region = match source {
        HandleRegion::Reactive(region) => region,
        _ => None,
    };
    // Invalidate a drag when its target or axis changes; controlled size updates
    // alone must not break capture.
    let drag_owner = (
        region,
        controls.clone(),
        can_resize,
        appearance.direction,
        appearance.is_reversed,
        appearance.is_rtl,
        is_overlay,
    );
    use_effect(use_reactive(&drag_owner, move |_| {
        if drag.peek().is_some() {
            drag.set(None);
        }
    }));
    let panel_state = (
        controls.clone(),
        region,
        is_collapsed,
        appearance.is_reversed,
        is_overlay,
    );
    use_effect(use_reactive(
        &panel_state,
        move |(controls, _, is_collapsed, is_reversed, is_overlay)| {
            let node = node.read();
            inert_panel.set(None);
            if is_collapsed {
                inert_panel.set(InertPanel::hold(
                    node.as_ref(),
                    controls.as_deref(),
                    is_reversed,
                    is_overlay,
                ));
            }
        },
    ));
    #[cfg(target_arch = "wasm32")]
    let cleanup_motion = motion.clone();
    use_drop(move || {
        drag.set(None);
        inert_panel.set(None);
        #[cfg(target_arch = "wasm32")]
        cleanup_motion.detach();
    });

    let should_reverse = move || {
        appearance.is_reversed
            ^ (is_horizontal && (appearance.is_rtl || is_rtl(node.peek().as_ref())))
    };
    let cancel = use_callback(move |event: PointerEvent| {
        if drag
            .peek()
            .as_ref()
            .is_some_and(|active| active.owns(&event))
        {
            let active = drag.write().take();
            #[cfg(target_arch = "wasm32")]
            if let Some(active) = &active {
                active.resume_motion();
            }
            drop(active);
        }
    });
    #[cfg(target_arch = "wasm32")]
    let start_motion = motion.clone();
    #[cfg(target_arch = "wasm32")]
    let toggle_motion = motion.clone();
    #[cfg(target_arch = "wasm32")]
    let key_motion = motion.clone();
    let pill_side = match appearance.pill_placement {
        ResizePillPlacement::Start => "start",
        ResizePillPlacement::End => "end",
        ResizePillPlacement::Center => "center",
        ResizePillPlacement::Auto if appearance.is_reversed ^ is_collapsed => "end",
        ResizePillPlacement::Auto => "start",
    };
    let style = (can_resize && !is_collapsed && size > 0.0)
        .then(|| format!("--astryx-resize-pane-size:{size}px"));
    rsx! {
        div { class: "astryx-resize-handle", role: "separator", tabindex: if matches!(source, HandleRegion::Controlled { .. }) && !has_bounds { -1 } else { 0 },
            dir: appearance.is_rtl.then_some("rtl"), style,
            "aria-label": label, "aria-controls": controls,
            "aria-orientation": if is_horizontal { "vertical" } else { "horizontal" },
            "aria-valuemin": values.as_ref().map(|v| v.min.to_string()),
            "aria-valuemax": values.as_ref().map(|v| v.aria_max.to_string()),
            "aria-valuenow": values.as_ref().map(|v| v.size.clamp(v.min, v.aria_max).to_string()),
            "aria-valuetext": is_collapsed.then_some(collapsed_text),
            "aria-disabled": is_disabled.then_some("true"),
            "data-overlay": is_overlay.then_some("true"),
            "data-divider": (appearance.has_divider && !is_overlay).then_some("true"),
            "data-auto-hide": (!appearance.is_always_visible).then_some("true"),
            "data-resizing": drag.read().is_some().then_some("true"),
            "data-pill-side": pill_side,
            onmounted: move |event| node.set(Some(event)),
            onpointerdown: move |event| {
                if !can_resize || drag.peek().is_some() { return; }
                let start = DragStart { direction: appearance.direction, should_reverse: should_reverse(), size, was_collapsed: is_collapsed };
                if let Some(active) = Drag::begin(&event, node.peek().as_ref(), start, region, #[cfg(target_arch = "wasm32")] start_motion.clone()) {
                    drag.set(Some(active));
                }
            },
            onpointermove: move |event| {
                if can_resize && let Some(active) = drag.peek().as_ref().filter(|active| active.owns(&event)) {
                    source.drag(active, &event, false);
                }
            },
            onpointerup: move |event| {
                if drag.peek().as_ref().is_some_and(|active| active.owns(&event)) {
                    let active = drag.write().take();
                    if can_resize && let Some(active) = active {
                        source.drag(&active, &event, true);
                    }
                }
            },
            onpointercancel: cancel, onlostpointercapture: cancel,
            ondoubleclick: move |_| {
                if can_resize && is_collapsible {
                    #[cfg(target_arch = "wasm32")]
                    toggle_motion.land().unwrap_or_else(|error|throw_val(error));
                    source.toggle();
                }
            },
            onkeydown: move |event| {
                if !can_resize || event.modifiers().intersects(Modifiers::ALT | Modifiers::CONTROL | Modifiers::META) { return; }
                let action=match event.key() {
                    Key::Home => SeparatorAction::Start,
                    Key::End => SeparatorAction::End,
                    Key::Enter if is_collapsible => SeparatorAction::Toggle,
                    Key::ArrowRight | Key::ArrowLeft if is_horizontal => SeparatorAction::Step {
                        is_growing:(event.key()==Key::ArrowRight)^should_reverse(),
                        is_shifted:event.modifiers().contains(Modifiers::SHIFT),
                    },
                    Key::ArrowDown | Key::ArrowUp if !is_horizontal => SeparatorAction::Step {
                        is_growing:(event.key()==Key::ArrowDown)^should_reverse(),
                        is_shifted:event.modifiers().contains(Modifiers::SHIFT),
                    },
                    _=>return,
                };
                #[cfg(target_arch = "wasm32")]
                key_motion.land().unwrap_or_else(|error|throw_val(error));
                match action {
                    SeparatorAction::Start=>source.jump(false),
                    SeparatorAction::End=>source.jump(true),
                    SeparatorAction::Toggle=>source.toggle(),
                    SeparatorAction::Step {is_growing,is_shifted}=>source.arrow(is_growing,is_shifted,size),
                }
                event.prevent_default();
            },
            if can_resize { span { class: "astryx-resize-handle-grab", "aria-hidden": "true" } }
            div { class: "astryx-resize-handle-grip",
                if let Some(children) = children { {children} }
                else { span { class: "astryx-resize-handle-pill", "aria-hidden": "true" } }
            }
        }
    }
}
