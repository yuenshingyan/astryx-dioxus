// Adapted from Astryx Layer/useLayer.tsx, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.

#[cfg(target_arch = "wasm32")]
mod browser;
mod surface;

use std::cell::Cell;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::rc::Rc;

#[cfg(target_arch = "wasm32")]
use dioxus::core::schedule_update;
use dioxus::core::{current_scope_id, has_context, provide_context};
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use web_sys::Element as DomElement;

#[cfg(target_arch = "wasm32")]
use self::browser::Controller;
use self::surface::{RenderOptions, SurfaceSlot};
use super::layer_provider::layer_inset_style;
use crate::SizeValue;

/// Logical position relative to the anchor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayerPlacement {
    /// Above the anchor.
    #[default]
    Above,
    /// Below the anchor.
    Below,
    /// Logical inline start.
    Start,
    /// Logical inline end.
    End,
}

impl LayerPlacement {
    /// The upstream placement spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Above => "above",
            Self::Below => "below",
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// Alignment along the edge shared with the anchor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayerAlignment {
    /// Logical start.
    Start,
    /// Centered on the anchor.
    #[default]
    Center,
    /// Logical end.
    End,
}

impl LayerAlignment {
    /// The upstream alignment spelling.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Center => "center",
            Self::End => "end",
        }
    }
}

/// Who authors the context layer's position.
#[derive(Clone, Debug, PartialEq)]
pub enum LayerPositioning {
    /// Derive logical CSS anchor positioning, clearance and viewport fitting.
    Anchor {
        /// Side of the anchor.
        placement: LayerPlacement,
        /// Alignment on that side.
        alignment: LayerAlignment,
        /// Flip-safe clearance. Omission means flush against the anchor.
        offset: Option<SizeValue>,
    },
    /// Keep the anchor-name wiring, but leave position styles to the caller.
    Custom,
}

impl Default for LayerPositioning {
    fn default() -> Self {
        Self::Anchor {
            placement: LayerPlacement::Above,
            alignment: LayerAlignment::Center,
            offset: None,
        }
    }
}

/// HTML container for an anchored surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LayerTag {
    /// Block container.
    #[default]
    Div,
    /// Inline container.
    Span,
}

/// Options for an anchored layer. Dismissal is opt-in.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct ContextLayerOptions {
    /// Use the native auto-popover light-dismiss behavior.
    pub light_dismiss: bool,
    /// Keep only the inert marker mounted until requested open.
    pub lazy_mount: bool,
    /// Called once when a show succeeds.
    pub on_show: Option<EventHandler<()>>,
    /// Called once when an open layer closes, including browser dismissal.
    pub on_hide: Option<EventHandler<()>>,
}

/// Options for a layer placed at caller-supplied viewport coordinates.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct FixedLayerOptions {
    /// Use the native auto-popover light-dismiss behavior.
    pub light_dismiss: bool,
    /// Called once when a show succeeds.
    pub on_show: Option<EventHandler<()>>,
    /// Called once when an open layer closes.
    pub on_hide: Option<EventHandler<()>>,
}

/// Rendering options for an anchored surface.
#[derive(Clone, Default, PartialEq)]
pub struct ContextLayerRenderProps {
    /// Native anchor placement or caller-owned positioning.
    pub positioning: LayerPositioning,
    /// Container tag.
    pub tag: LayerTag,
    /// Caller-owned ARIA role.
    pub role: Option<String>,
    /// Caller-owned accessible name.
    pub label: Option<String>,
    /// Caller-owned CSS classes.
    pub class: String,
    /// Caller declarations, merged after derived layer declarations.
    pub style: String,
    /// Hover ownership stays with the caller.
    pub on_mouse_enter: Option<EventHandler<MouseEvent>>,
    /// Hover ownership stays with the caller.
    pub on_mouse_leave: Option<EventHandler<MouseEvent>>,
}

/// Rendering options for a fixed surface. Coordinates are viewport CSS pixels.
#[derive(Clone, Default, PartialEq)]
pub struct FixedLayerRenderProps {
    /// Horizontal position. Must be finite.
    pub x: f64,
    /// Vertical position. Must be finite.
    pub y: f64,
    /// Caller-owned CSS classes.
    pub class: String,
    /// Caller declarations, merged after coordinates.
    pub style: String,
}

/// A recoverable failure at a layer's browser boundary.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LayerError {
    /// An anchored binding did not contain a DOM element.
    InvalidAnchor,
    /// A layer or marker did not contain the expected DOM element.
    InvalidSurface,
    /// Coordinates or clearance were not valid finite CSS geometry.
    InvalidGeometry,
    /// The browser rejected a layer operation.
    BrowserOperation,
    /// The owning component was already removed.
    Disposed,
}

impl Display for LayerError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidAnchor => "cannot bind layer anchor: mounted data is not a DOM element",
            Self::InvalidSurface => {
                "cannot mount layer: mounted data is not the expected DOM element"
            }
            Self::InvalidGeometry => "cannot position layer: coordinates or clearance are invalid",
            Self::BrowserOperation => "cannot update layer: the browser rejected the operation",
            Self::Disposed => "cannot update layer: its owning component was removed",
        })
    }
}

impl Error for LayerError {}

mod sealed {
    pub trait Sealed {}
}

/// The two supported option types for [`use_layer`].
///
/// Separate result types preserve the source's context/fixed overloads: fixed
/// layers have no anchor binding, and each mode takes its own render properties.
pub trait LayerOptions: sealed::Sealed {
    /// The corresponding typed layer handle.
    type Handle;
    /// Hook dispatch for the supported option types.
    #[doc(hidden)]
    fn build(self) -> Self::Handle;
}

impl sealed::Sealed for ContextLayerOptions {}
impl sealed::Sealed for FixedLayerOptions {}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum Mode {
    Context { is_lazy: bool },
    Fixed,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) struct Config {
    pub mode: Mode,
    pub light_dismiss: bool,
    pub keeps_anchor_clear: bool,
    pub on_show: Option<EventHandler<()>>,
    pub on_hide: Option<EventHandler<()>>,
}

#[derive(Clone)]
struct CallIds(Rc<Cell<u64>>);

pub(super) struct Core {
    pub id: String,
    pub anchor_id: String,
    pub is_open: Signal<bool>,
    pub is_requested: Signal<bool>,
    pub error: Signal<Option<LayerError>>,
    pub is_disposed: Cell<bool>,
    #[cfg(target_arch = "wasm32")]
    pub next_surface: Cell<u64>,
    #[cfg(target_arch = "wasm32")]
    controller: Controller,
}

#[derive(Clone)]
pub(super) struct Binding(pub Rc<Core>);

impl PartialEq for Binding {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

impl Binding {
    pub fn show(&self) -> Result<(), LayerError> {
        if self.0.is_disposed.get() {
            return Err(LayerError::Disposed);
        }
        #[cfg(target_arch = "wasm32")]
        let result = self.0.controller.show();
        #[cfg(not(target_arch = "wasm32"))]
        let result = {
            set_signal(self.0.is_requested, true);
            Ok(())
        };
        self.record(&result);
        result
    }

    pub fn hide(&self) -> Result<(), LayerError> {
        if self.0.is_disposed.get() {
            return Err(LayerError::Disposed);
        }
        #[cfg(target_arch = "wasm32")]
        let result = self.0.controller.hide();
        #[cfg(not(target_arch = "wasm32"))]
        let result = {
            set_signal(self.0.is_requested, false);
            Ok(())
        };
        self.record(&result);
        result
    }

    pub fn record(&self, result: &Result<(), LayerError>) {
        if !self.0.is_disposed.get() {
            let next = result.as_ref().err().copied();
            if *self.0.error.peek() != next {
                let mut error = self.0.error;
                error.set(next);
            }
        }
    }

    fn dispose(&self) {
        #[cfg(target_arch = "wasm32")]
        {
            if self.0.is_disposed.replace(true) {
                return;
            }
            self.0.controller.dispose();
        }
        #[cfg(not(target_arch = "wasm32"))]
        self.0.is_disposed.set(true);
    }
}

/// An anchored layer and its shared logical open state.
#[derive(Clone, PartialEq)]
pub struct ContextLayer {
    binding: Binding,
    config: Config,
    inset: Option<String>,
}

impl ContextLayer {
    /// Stable surface ID for caller-owned ARIA relationships.
    pub fn id(&self) -> &str {
        &self.binding.0.id
    }
    /// CSS anchor name, held only while the layer is shown or exiting.
    pub fn anchor_id(&self) -> &str {
        &self.binding.0.anchor_id
    }
    /// Whether the browser has shown this layer.
    pub fn is_open(&self) -> bool {
        !self.binding.0.is_disposed.get() && *self.binding.0.is_open.read()
    }
    /// Request opening. A not-yet-mounted or boxless anchor waits for readiness.
    pub fn show(&self) -> Result<(), LayerError> {
        self.binding.show()
    }
    /// Hide and cancel pending shows.
    pub fn hide(&self) -> Result<(), LayerError> {
        self.binding.hide()
    }
    /// Bind the caller-owned trigger from its mounted event.
    pub fn on_mounted(&self, event: MountedEvent) -> Result<(), LayerError> {
        if self.binding.0.is_disposed.get() {
            return Err(LayerError::Disposed);
        }
        #[cfg(target_arch = "wasm32")]
        let result = self.binding.0.controller.mount_anchor(event);
        #[cfg(not(target_arch = "wasm32"))]
        let result = {
            drop(event);
            Err(LayerError::InvalidAnchor)
        };
        self.binding.record(&result);
        result
    }
    /// Set the native trigger ref directly, including SVG or foreign-document anchors.
    #[cfg(target_arch = "wasm32")]
    pub fn set_anchor(&self, element: Option<&DomElement>) -> Result<(), LayerError> {
        if self.binding.0.is_disposed.get() {
            return Err(LayerError::Disposed);
        }
        let result = self.binding.0.controller.set_anchor(element.cloned());
        self.binding.record(&result);
        result
    }
    /// Release a trigger ref. A same-task rebind to the same node cancels it.
    pub fn clear_anchor(&self) -> Result<(), LayerError> {
        if self.binding.0.is_disposed.get() {
            return Err(LayerError::Disposed);
        }
        #[cfg(target_arch = "wasm32")]
        self.binding.0.controller.clear_anchor();
        Ok(())
    }
    /// Render unconditionally. Context mode emits only a marker during SSR.
    pub fn render(&self, children: Element, props: ContextLayerRenderProps) -> Element {
        if self.binding.0.is_disposed.get() {
            return Err(LayerError::Disposed.into());
        }
        if let LayerPositioning::Anchor {
            offset: Some(offset),
            ..
        } = &props.positioning
        {
            offset_css(offset)?;
        }
        rsx! { SurfaceSlot { binding: self.binding.clone(), config: self.config, inset: self.inset.clone(), options: RenderOptions::Context(props), children } }
    }
    /// The latest recoverable layer error.
    pub fn error(&self) -> Option<LayerError> {
        if self.binding.0.is_disposed.get() {
            None
        } else {
            *self.binding.0.error.read()
        }
    }
}

/// A layer with caller-authored viewport coordinates and no trigger ref.
#[derive(Clone, PartialEq)]
pub struct FixedLayer {
    binding: Binding,
    config: Config,
}

impl FixedLayer {
    /// Stable surface ID for caller-owned ARIA relationships.
    pub fn id(&self) -> &str {
        &self.binding.0.id
    }
    /// Whether the browser has shown this layer.
    pub fn is_open(&self) -> bool {
        !self.binding.0.is_disposed.get() && *self.binding.0.is_open.read()
    }
    /// Request opening, replayed after its rendered surface mounts if necessary.
    pub fn show(&self) -> Result<(), LayerError> {
        self.binding.show()
    }
    /// Hide and cancel pending shows.
    pub fn hide(&self) -> Result<(), LayerError> {
        self.binding.hide()
    }
    /// Render a fixed layer at finite viewport coordinates.
    pub fn render(&self, children: Element, props: FixedLayerRenderProps) -> Element {
        if self.binding.0.is_disposed.get() {
            return Err(LayerError::Disposed.into());
        }
        if !props.x.is_finite() || !props.y.is_finite() {
            return Err(LayerError::InvalidGeometry.into());
        }
        rsx! { SurfaceSlot { binding: self.binding.clone(), config: self.config, inset: None, options: RenderOptions::Fixed(props), children } }
    }
    /// The latest recoverable layer error.
    pub fn error(&self) -> Option<LayerError> {
        if self.binding.0.is_disposed.get() {
            None
        } else {
            *self.binding.0.error.read()
        }
    }
}

impl LayerOptions for ContextLayerOptions {
    type Handle = ContextLayer;
    fn build(self) -> ContextLayer {
        use_layer_internal(self, false)
    }
}

impl LayerOptions for FixedLayerOptions {
    type Handle = FixedLayer;
    fn build(self) -> FixedLayer {
        let (binding, config) = use_binding(Config {
            mode: Mode::Fixed,
            light_dismiss: self.light_dismiss,
            keeps_anchor_clear: false,
            on_show: self.on_show,
            on_hide: self.on_hide,
        });
        FixedLayer { binding, config }
    }
}

/// Retain a context or fixed native popover with typed render properties.
///
/// Pass [`ContextLayerOptions`] for an anchored layer or [`FixedLayerOptions`]
/// for viewport coordinates. The layer owns presentation, not focus management
/// or dismissal policy beyond optional native light dismissal. Callers supply
/// content, ARIA semantics and application actions. Rendering is safe on SSR.
pub fn use_layer<O: LayerOptions>(options: O) -> O::Handle {
    options.build()
}

// The shared source implementation retains Core's anchor-clear opt-in without
// adding it to the public ContextLayerOptions contract.
pub(crate) fn use_layer_internal(
    options: ContextLayerOptions,
    keeps_anchor_clear: bool,
) -> ContextLayer {
    let (binding, config) = use_binding(Config {
        mode: Mode::Context {
            is_lazy: options.lazy_mount,
        },
        light_dismiss: options.light_dismiss,
        keeps_anchor_clear,
        on_show: options.on_show,
        on_hide: options.on_hide,
    });
    ContextLayer {
        binding,
        config,
        inset: layer_inset_style(),
    }
}

fn use_binding(config: Config) -> (Binding, Config) {
    let id = use_hook(|| {
        let calls = has_context::<CallIds>()
            .unwrap_or_else(|| provide_context(CallIds(Rc::new(Cell::new(0)))));
        let next = calls.0.get();
        calls.0.set(next.saturating_add(1));
        format!("astryx-layer-{}-{next}", current_scope_id().0)
    });
    let is_open = use_signal(|| false);
    let is_requested = use_signal(|| false);
    let error = use_signal(|| None);
    let binding = use_hook(|| {
        Binding(Rc::new(Core {
            anchor_id: format!("--{id}"),
            #[cfg(target_arch = "wasm32")]
            controller: Controller::new(
                id.clone(),
                format!("--{id}"),
                config,
                is_open,
                is_requested,
                error,
                schedule_update(),
            ),
            id,
            is_open,
            is_requested,
            error,
            is_disposed: Cell::new(false),
            #[cfg(target_arch = "wasm32")]
            next_surface: Cell::new(0),
        }))
    });
    let cleanup = binding.clone();
    use_drop(move || cleanup.dispose());
    #[cfg(target_arch = "wasm32")]
    {
        let committed = binding.clone();
        let mut effect = use_effect(move || {
            let result = committed.0.controller.configure(config);
            committed.record(&result);
        });
        effect.mark_dirty();
    }
    (binding, config)
}

pub(super) fn offset_css(value: &SizeValue) -> Result<String, LayerError> {
    // Clearance is a signed CSS margin, unlike a width using SizeValue::as_css.
    match value {
        SizeValue::Pixels(value) if value.is_finite() => Ok(format!("{value}px")),
        SizeValue::Pixels(_) => Err(LayerError::InvalidGeometry),
        SizeValue::Css(_) => value.as_css().map_err(|_| LayerError::InvalidGeometry),
    }
}

pub(super) fn set_signal(mut signal: Signal<bool>, value: bool) {
    if *signal.peek() != value {
        signal.set(value);
    }
}
