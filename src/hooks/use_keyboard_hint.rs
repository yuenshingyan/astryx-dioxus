//! One-time composite navigation hint from Astryx hooks/useKeyboardHint.tsx.

#[cfg(target_arch = "wasm32")]
mod browser;

use std::cell::Cell;
#[cfg(target_arch = "wasm32")]
use std::cell::RefCell;
use std::rc::Rc;
#[cfg(target_arch = "wasm32")]
use std::rc::Weak;

use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use self::browser::Controller;
use super::anchored_hint::render_anchored_hint;
use crate::i18n::use_message;
#[cfg(target_arch = "wasm32")]
use crate::layer::use_layer_depth;
use crate::{ContextLayer, ContextLayerOptions, Kbd, LayerError, use_layer};

/// Which arrow glyphs explain the composite's navigation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyboardHintOrientation {
    /// Left and right arrows.
    #[default]
    Horizontal,
    /// Up and down arrows.
    Vertical,
    /// All four arrows.
    Both,
}

impl KeyboardHintOrientation {
    fn keys(self) -> &'static [&'static str] {
        match self {
            Self::Horizontal => &["left", "right"],
            Self::Vertical => &["up", "down"],
            Self::Both => &["left", "right", "up", "down"],
        }
    }
}

/// Policy for one keyboard-hint instance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UseKeyboardHintOptions {
    /// Navigation arrows to display.
    pub orientation: KeyboardHintOrientation,
    /// Explicit optional time limit. The default has no time limit.
    /// Delays above the browser's signed timer range use that maximum range.
    pub dismiss_after_ms: Option<u32>,
    /// Whether keyboard focus can reveal this hint.
    pub is_enabled: bool,
}

impl Default for UseKeyboardHintOptions {
    fn default() -> Self {
        Self {
            orientation: KeyboardHintOrientation::Horizontal,
            dismiss_after_ms: None,
            is_enabled: true,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Ready,
    Visible,
    Dismissed,
    Disposed,
}

struct Model {
    phase: Cell<Phase>,
    #[cfg(target_arch = "wasm32")]
    controller: RefCell<Option<Weak<Controller>>>,
}

impl Model {
    fn dismiss(&self, layer: &ContextLayer) -> Result<(), LayerError> {
        if self.phase.get() == Phase::Disposed {
            return Ok(());
        }
        self.phase.set(Phase::Dismissed);
        #[cfg(target_arch = "wasm32")]
        if let Some(controller) = self.controller.borrow().as_ref().and_then(Weak::upgrade) {
            controller.cancel_dismissal();
        }
        let result = layer.hide();
        let released = layer.clear_anchor();
        result.and(released)
    }
}

/// Composite-container bindings and the retained hint element.
///
/// Bind all four handlers to the composite, including `on_mounted` for its
/// actual DOM boundary. `on_focus` can be bound to bubbling `onfocusin` and
/// `on_blur` to `onfocusout`. Render `hint_element` unconditionally in the tree.
/// The hint is passive and hidden from assistive technology; keep the widget's
/// own accessible name and keyboard behavior independently of this decoration.
pub struct UseKeyboardHint {
    /// Render unconditionally. The shared layer owns visibility and hosting.
    pub hint_element: Element,
    /// Record the composite's DOM boundary after mounting.
    pub on_mounted: EventHandler<MountedEvent>,
    /// Show on focus-visible entry from outside the composite.
    pub on_focus: EventHandler<FocusEvent>,
    /// Follow focus within the composite; dismiss when focus leaves it.
    pub on_blur: EventHandler<FocusEvent>,
    /// Dismiss on the first arrow, without consuming navigation. Escape uses
    /// the shared layer stack and never moves focus to the hint.
    pub on_key_down: EventHandler<KeyboardEvent>,
}

/// Teach arrow navigation once per mounted composite instance.
///
/// Pointer focus does not show the hint. After arrow navigation, Escape,
/// optional timeout or focus leaving, this instance does not show again.
/// The default persists until one of those actions, with no reading deadline.
/// The trailing label comes from `@astryx.keyboardHint.toNavigate` in the
/// existing internationalization provider, with the source English fallback.
pub fn use_keyboard_hint(options: UseKeyboardHintOptions) -> UseKeyboardHint {
    let model = use_hook(|| {
        Rc::new(Model {
            phase: Cell::new(Phase::Ready),
            #[cfg(target_arch = "wasm32")]
            controller: RefCell::new(None),
        })
    });
    let shown = model.clone();
    let on_show = use_callback(move |()| {
        if shown.phase.get() == Phase::Disposed {
            return;
        }
        shown.phase.set(Phase::Visible);
        #[cfg(target_arch = "wasm32")]
        if let Some(controller) = shown.controller.borrow().as_ref().and_then(Weak::upgrade) {
            controller.shown();
        }
    });
    let hidden = model.clone();
    let on_hide = use_callback(move |()| {
        if hidden.phase.get() == Phase::Visible {
            hidden.phase.set(Phase::Ready);
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(controller) = hidden.controller.borrow().as_ref().and_then(Weak::upgrade) {
            controller.hidden();
        }
    });
    let layer = use_layer(ContextLayerOptions {
        on_show: Some(on_show),
        on_hide: Some(on_hide),
        ..Default::default()
    });
    #[cfg(target_arch = "wasm32")]
    let controller = {
        let depth = use_layer_depth().saturating_add(1);
        let owner = model.clone();
        let surface = layer.clone();
        let controller = use_hook(move || Controller::new(owner, surface, options, depth));
        *model.controller.borrow_mut() = Some(Rc::downgrade(&controller));
        let current = controller.clone();
        let mut effect = use_effect(move || current.configure(options, depth));
        effect.mark_dirty();
        controller
    };
    let cleanup_model = model.clone();
    let cleanup_layer = layer.clone();
    #[cfg(target_arch = "wasm32")]
    let cleanup_controller = controller.clone();
    use_drop(move || {
        cleanup_model.phase.set(Phase::Disposed);
        #[cfg(target_arch = "wasm32")]
        cleanup_controller.dispose();
        let _ = cleanup_layer.hide();
        let _ = cleanup_layer.clear_anchor();
    });

    #[cfg(target_arch = "wasm32")]
    let mounted_controller = controller.clone();
    let on_mounted = use_callback(move |event: MountedEvent| {
        #[cfg(target_arch = "wasm32")]
        mounted_controller.mount(event);
        #[cfg(not(target_arch = "wasm32"))]
        drop(event);
    });
    #[cfg(target_arch = "wasm32")]
    let focus_controller = controller.clone();
    let on_focus = use_callback(move |event: FocusEvent| {
        #[cfg(target_arch = "wasm32")]
        focus_controller.focus(event);
        #[cfg(not(target_arch = "wasm32"))]
        drop(event);
    });
    let on_blur = use_callback(move |event: FocusEvent| {
        #[cfg(target_arch = "wasm32")]
        controller.blur(event);
        #[cfg(not(target_arch = "wasm32"))]
        drop(event);
    });
    let keyed_layer = layer.clone();
    let on_key_down = use_callback(move |event: KeyboardEvent| {
        if model.phase.get() == Phase::Visible
            && matches!(
                event.key(),
                Key::ArrowLeft | Key::ArrowRight | Key::ArrowUp | Key::ArrowDown
            )
        {
            let _ = model.dismiss(&keyed_layer);
        }
    });
    let label = use_message("@astryx.keyboardHint.toNavigate", "to navigate");
    let keys = options.orientation.keys();
    let content = rsx! {
        span { "aria-hidden": "true",
            span { class: "astryx-anchored-hint__keys",
                for key in keys { Kbd { key: "{key}", keys: (*key).to_owned() } }
            }
            span { class: "astryx-anchored-hint__label", "{label}" }
        }
    };
    UseKeyboardHint {
        hint_element: render_anchored_hint(&layer, content, false),
        on_mounted,
        on_focus,
        on_blur,
        on_key_down,
    }
}
