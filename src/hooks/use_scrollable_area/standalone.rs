use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::core::AttributeValue;
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;

use crate::{ScrollAxis, ScrollOverscroll, ScrollableAreaRole, ScrollableAreaStickyContainment};

use super::CONTROLLER;

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

/// Keyboard access to a caller-owned scroll area.
#[derive(Clone, PartialEq, Eq)]
pub enum ScrollKeyboardAccess {
    /// The integration already provides keyboard access to the full scroll range.
    Content,
    /// Give the viewport a named Tab stop while it can scroll.
    Viewport {
        /// Concise accessible name; must not be blank.
        label: String,
        /// Defaults to a group; use a region only for a landmark.
        role: Option<ScrollableAreaRole>,
    },
    /// On forward Tab entry, prefer a first native link or button if it preserves scrolling.
    ContentOrViewport {
        /// Concise name for the viewport fallback; must not be blank.
        label: String,
        /// Defaults to a group; use a region only for a landmark.
        role: Option<ScrollableAreaRole>,
    },
}

impl ScrollKeyboardAccess {
    fn name_and_role(&self) -> Option<(&str, &'static str)> {
        match self {
            Self::Content => None,
            Self::Viewport { label, role } | Self::ContentOrViewport { label, role } => {
                let role = match role.unwrap_or_default() {
                    ScrollableAreaRole::Group => "group",
                    ScrollableAreaRole::Region => "region",
                };
                let label = label.trim();
                (!label.is_empty()).then_some((label, role))
            }
        }
    }
}

/// Logical edge state on one axis. Unrequested and fitting axes are at both edges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScrollAxisState {
    /// The requested axis has scroll-capable computed overflow and more than 1px of range.
    pub is_scrollable: bool,
    /// The offset is within 1px of the logical start.
    pub at_start: bool,
    /// The offset is within 1px of the logical end.
    pub at_end: bool,
}

impl Default for ScrollAxisState {
    fn default() -> Self {
        Self {
            is_scrollable: false,
            at_start: true,
            at_end: true,
        }
    }
}

impl From<[bool; 3]> for ScrollAxisState {
    fn from([is_scrollable, at_start, at_end]: [bool; 3]) -> Self {
        Self {
            is_scrollable,
            at_start,
            at_end,
        }
    }
}

/// Effective scroll state for the two logical axes of a viewport.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ScrollableAreaState {
    /// Inline state, in the viewport's writing mode and direction.
    pub inline: ScrollAxisState,
    /// Block state, in the viewport's writing mode and direction.
    pub block: ScrollAxisState,
}

/// Settings for [`use_scrollable_area`].
#[derive(Clone, PartialEq, Eq)]
pub struct UseScrollableAreaOptions {
    /// Required logical scrolling intent.
    pub axis: ScrollAxis,
    /// Required source of keyboard access.
    pub keyboard_access: ScrollKeyboardAccess,
    /// Whether effective axes contain gestures at an edge (default: allow).
    pub overscroll: ScrollOverscroll,
    /// When the viewport establishes a Sticky boundary (default: when scrollable).
    pub sticky_containment: ScrollableAreaStickyContainment,
}

impl UseScrollableAreaOptions {
    /// Creates options with the required axis and keyboard owner and default scrolling policies.
    pub fn new(axis: ScrollAxis, keyboard_access: ScrollKeyboardAccess) -> Self {
        Self {
            axis,
            keyboard_access,
            overscroll: ScrollOverscroll::Allow,
            sticky_containment: ScrollableAreaStickyContainment::WhenScrollable,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
struct Measurement {
    state: ScrollableAreaState,
    keeps_viewport_focus: bool,
}

/// Prop getters and reactive state for one caller-owned viewport/content pair.
pub struct UseScrollableArea {
    id: String,
    axis: ScrollAxis,
    keyboard_access: ScrollKeyboardAccess,
    measurement: Signal<Measurement>,
    mounted: EventHandler<()>,
}

impl UseScrollableArea {
    /// Reads the latest per-axis state, subscribing the caller to changes.
    /// Before live measurement (including during SSR), both axes are inactive.
    pub fn state(&self) -> ScrollableAreaState {
        let mut state = self.measurement.read().state;
        if self.axis == ScrollAxis::Inline {
            state.block = ScrollAxisState::default();
        }
        if self.axis == ScrollAxis::Block {
            state.inline = ScrollAxisState::default();
        }
        state
    }

    /// Composes the viewport attributes. Include resolved CSS classes, inline styles and
    /// any `onmounted` ref in `attributes`, then spread the result once on a native box.
    /// The hook owns inline overflow and chaining in the DOM. Keep the native focus ring
    /// or supply an equivalent `:focus-visible` style through the caller's class.
    pub fn get_viewport_props(&self, mut attributes: Vec<Attribute>) -> Vec<Attribute> {
        let name_and_role = self.keyboard_access.name_and_role();
        let state = self.state();
        attributes.retain(|attr| match attr.name {
            "data-astryx-scroll-viewport"
            | "data-scroll-axis"
            | "data-scrollable-inline"
            | "data-scrollable-block"
            | "data-scroll-inline-start"
            | "data-scroll-inline-end"
            | "data-scroll-block-start"
            | "data-scroll-block-end" => false,
            "aria-label" | "aria-labelledby" | "role" | "tabindex" => name_and_role.is_none(),
            "overflow"
            | "overflow-x"
            | "overflow-y"
            | "overflow-inline"
            | "overflow-block"
            | "overscroll-behavior"
            | "overscroll-behavior-x"
            | "overscroll-behavior-y"
            | "overscroll-behavior-inline"
            | "overscroll-behavior-block" => attr.namespace != Some("style"),
            _ => true,
        });
        attributes.extend([
            Attribute::new("data-astryx-scroll-viewport", self.id.clone(), None, false),
            Attribute::new("data-scroll-axis", axis_name(self.axis), None, false),
            flag("data-scrollable-inline", state.inline.is_scrollable),
            flag("data-scrollable-block", state.block.is_scrollable),
            flag("data-scroll-inline-start", state.inline.at_start),
            flag("data-scroll-inline-end", state.inline.at_end),
            flag("data-scroll-block-start", state.block.at_start),
            flag("data-scroll-block-end", state.block.at_end),
        ]);
        if let Some((label, role)) = name_and_role {
            let tabindex = if state.inline.is_scrollable || state.block.is_scrollable {
                Some("0")
            } else {
                self.measurement.read().keeps_viewport_focus.then_some("-1")
            };
            attributes.extend([
                Attribute::new("aria-label", label.to_owned(), None, false),
                Attribute::new("role", role, None, false),
                Attribute::new("tabindex", tabindex, None, false),
            ]);
        }
        compose_mount(attributes, self.mounted)
    }

    /// Composes caller attributes and the mounted ref for a real, observed content box.
    /// Spread once on a descendant of the viewport; do not use `display: contents`.
    pub fn get_content_props(&self, mut attributes: Vec<Attribute>) -> Vec<Attribute> {
        attributes.retain(|attr| attr.name != "data-scroll-content");
        attributes.push(Attribute::new(
            "data-scroll-content",
            self.id.clone(),
            None,
            false,
        ));
        compose_mount(attributes, self.mounted)
    }
}

/// Adds logical-axis scrolling to caller-owned native viewport and content boxes.
///
/// Resolve caller classes, styles and mounted callbacks before using the getters.
/// Spread each result once on its box. A blank name is treated as caller-owned
/// keyboard access rather than creating an unnamed Tab stop.
///
/// ```rust
/// use astryx_dioxus::{ScrollAxis, ScrollKeyboardAccess, UseScrollableAreaOptions, use_scrollable_area};
/// use dioxus::prelude::*;
///
/// fn activity() -> Element {
///     let area = use_scrollable_area(UseScrollableAreaOptions::new(
///         ScrollAxis::Block,
///         ScrollKeyboardAccess::Viewport { label: "Activity history".into(), role: None },
///     ));
///     rsx! {
///         section { ..area.get_viewport_props(vec![Attribute::new("style", "max-height:12rem", None, false)]),
///             div { ..area.get_content_props(vec![]), "Activity history" }
///         }
///     }
/// }
/// ```
pub fn use_scrollable_area(options: UseScrollableAreaOptions) -> UseScrollableArea {
    let id = use_hook(|| format!("scroll-hook-{}", NEXT_ID.fetch_add(1, Ordering::Relaxed)));
    let mut measurement = use_signal(Measurement::default);
    let mut revision = use_signal(|| 0usize);
    let mut bound_revision = use_signal(|| 0usize);
    let mut controller = use_signal(|| None::<document::Eval>);
    let wants_viewport = options.keyboard_access.name_and_role().is_some();
    let keyboard = match (&options.keyboard_access, wants_viewport) {
        (ScrollKeyboardAccess::ContentOrViewport { .. }, true) => "contentOrViewport",
        (_, true) => "viewport",
        (_, false) => "content",
    };
    let config = (
        (
            axis_name(options.axis),
            options.sticky_containment == ScrollableAreaStickyContainment::Always,
            options.overscroll == ScrollOverscroll::Contain,
        ),
        None::<String>,
        keyboard,
    );
    let binding_id = id.clone();
    use_effect(use_reactive(&config, move |config| {
        let revision_at_mount = revision();
        if revision_at_mount == *bound_revision.peek() {
            if let Some(eval) = *controller.peek() {
                let _ = eval.send(config);
            }
            return;
        }
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(false);
        }
        bound_revision.set(revision_at_mount);
        let mut eval = document::eval(CONTROLLER);
        let _ = eval.send((&binding_id, config, true));
        controller.set(Some(eval));
        spawn(async move {
            while let Ok(([inline, block], keeps_viewport_focus)) =
                eval.recv::<([[bool; 3]; 2], bool)>().await
            {
                if *revision.peek() != revision_at_mount {
                    break;
                }
                let next = Measurement {
                    state: ScrollableAreaState {
                        inline: inline.into(),
                        block: block.into(),
                    },
                    keeps_viewport_focus,
                };
                if *measurement.peek() != next {
                    measurement.set(next);
                }
            }
        });
    }));
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(false);
        }
    });
    let mounted = use_callback(move |()| revision += 1);
    UseScrollableArea {
        id,
        axis: options.axis,
        keyboard_access: options.keyboard_access,
        measurement,
        mounted,
    }
}

fn axis_name(axis: ScrollAxis) -> &'static str {
    match axis {
        ScrollAxis::Inline => "inline",
        ScrollAxis::Block => "block",
        ScrollAxis::Both => "both",
    }
}

fn flag(name: &'static str, value: bool) -> Attribute {
    Attribute::new(name, value.then_some("true"), None, false)
}

fn compose_mount(mut attributes: Vec<Attribute>, mounted: EventHandler<()>) -> Vec<Attribute> {
    let mut caller_refs = Vec::new();
    attributes.retain(|attr| {
        if attr.name != "onmounted" {
            return true;
        }
        if let AttributeValue::Listener(listener) = &attr.value {
            caller_refs.push(listener.clone());
        }
        false
    });
    let handler = AttributeValue::listener(move |event: Event<PlatformEventData>| {
        mounted.call(());
        for caller_ref in &caller_refs {
            caller_ref.call(event.clone().into_any());
        }
    });
    attributes.push(Attribute::new("onmounted", handler, None, false));
    attributes.sort_by_key(|attr| attr.name);
    attributes
}
