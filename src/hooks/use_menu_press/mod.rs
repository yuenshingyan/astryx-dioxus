//! Pointer press and release behavior for custom menus and listboxes.

use dioxus::html::onmounted;
use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(any(target_arch = "wasm32", test))]
mod policy;

/// Pointer that opened a press-driven menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuPressPointerType {
    /// Mouse or trackpad primary button.
    Mouse,
    /// A finger on a touch surface.
    Touch,
    /// A pen on a touch surface.
    Pen,
}

/// A DOM element reported by the menu press model.
#[derive(Clone, Debug, PartialEq)]
pub struct MenuPressElement {
    #[cfg(target_arch = "wasm32")]
    element: web_sys::HtmlElement,
}

impl MenuPressElement {
    /// The element's `id`, when nonempty.
    pub fn id(&self) -> Option<String> {
        #[cfg(target_arch = "wasm32")]
        {
            let id = self.element.id();
            (!id.is_empty()).then_some(id)
        }
        #[cfg(not(target_arch = "wasm32"))]
        None
    }

    /// Wrap a browser element, for example to return a custom scroller.
    #[cfg(target_arch = "wasm32")]
    pub fn from_element(element: web_sys::HtmlElement) -> Self {
        Self { element }
    }

    /// The underlying browser element.
    #[cfg(target_arch = "wasm32")]
    pub fn as_element(&self) -> &web_sys::HtmlElement {
        &self.element
    }
}

/// Native release reported to a custom activation handler.
#[derive(Clone, Debug)]
pub struct MenuPressRelease {
    #[cfg(target_arch = "wasm32")]
    event: web_sys::PointerEvent,
}

impl MenuPressRelease {
    /// The underlying release, including its button and modifier keys.
    #[cfg(target_arch = "wasm32")]
    pub fn as_pointer_event(&self) -> &web_sys::PointerEvent {
        &self.event
    }
}

/// Configuration for [`use_menu_press`].
#[derive(Clone, Debug, PartialEq)]
pub struct UseMenuPressOptions {
    /// CSS selector matching enabled rows only. A nonmatching row or divider clears the highlight.
    pub item_selector: String,
    /// Whether press tracking is enabled. Defaults to `true`.
    pub is_enabled: bool,
    /// Override how long touch and pen must rest on the trigger. An earlier release keeps its click.
    pub long_press_delay_ms: Option<u32>,
    /// Open the menu on press. Return `false` if it closed instead or did not open.
    pub on_trigger_press: Option<Callback<MenuPressPointerType, bool>>,
    /// Replace the default focus highlight, e.g. to drive a listbox's `aria-activedescendant`.
    pub on_highlight: Option<EventHandler<Option<MenuPressElement>>>,
    /// Replace the default row click. Receives the hit-tested row and the native release.
    pub on_activate: Option<EventHandler<(MenuPressElement, MenuPressRelease)>>,
    /// Dismiss after a tracked mouse release outside the menu and trigger.
    pub on_dismiss: Option<EventHandler<()>>,
    /// Override the scroll target. Return `None` to disable edge autoscroll.
    pub get_scroller: Option<Callback<(), Option<MenuPressElement>>>,
}

impl UseMenuPressOptions {
    /// Create enabled options for a required enabled-row selector.
    pub fn new(item_selector: impl Into<String>) -> Self {
        Self {
            item_selector: item_selector.into(),
            is_enabled: true,
            long_press_delay_ms: None,
            on_trigger_press: None,
            on_highlight: None,
            on_activate: None,
            on_dismiss: None,
            get_scroller: None,
        }
    }
}

/// Bindings for one custom menu or listbox and its optional trigger.
#[derive(Clone)]
pub struct UseMenuPress {
    menu_ref: Callback<MountedEvent>,
    trigger_ref: Callback<MountedEvent>,
    #[cfg(target_arch = "wasm32")]
    controller: dom::Controller,
}

impl UseMenuPress {
    /// Spread on the required menu root. Binds the mounted element as the menu ref and
    /// adds `data-astryx-menu-press` to identify the innermost press surface.
    pub fn menu_props(&self) -> Vec<Attribute> {
        let menu_ref = self.menu_ref;
        vec![
            Attribute::new("data-astryx-menu-press", "", None, false),
            onmounted(move |event| menu_ref.call(event)),
        ]
    }

    pub(crate) fn on_items_pointer_down(&self, event: &PointerEvent) {
        if !event.default_action_enabled() {
            return;
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(native) = event.data().downcast::<web_sys::PointerEvent>() {
            self.controller.menu_pointer_down(native.clone());
        }
    }

    pub(crate) fn bind_items(&self, event: MountedEvent) {
        #[cfg(target_arch = "wasm32")]
        self.controller.only_menu_items();
        self.menu_ref.call(event);
    }

    /// Spread on the optional trigger to bind its native pointerdown and contextmenu handlers.
    /// Keep a click handler for keyboard activation and taps released before a delay.
    pub fn trigger_props(&self) -> Vec<Attribute> {
        let trigger_ref = self.trigger_ref;
        vec![onmounted(move |event| trigger_ref.call(event))]
    }

    /// Call synchronously in the trigger click handler. When `true`, the press has
    /// already opened or closed the menu; do not toggle it again.
    pub fn is_trigger_click_from_press(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            self.controller.is_trigger_click_from_press()
        }
        #[cfg(not(target_arch = "wasm32"))]
        false
    }

    /// End the held gesture without activating or dismissing. Call when the menu closes.
    pub fn cancel(&self) {
        #[cfg(target_arch = "wasm32")]
        self.controller.cancel();
    }
}

/// Add press-to-pick behavior to a custom menu or listbox in browser Wasm.
///
/// Supply roles, focusable rows, keyboard behavior and accessible names separately.
/// Set `touch-action: pinch-zoom` when rows fit or `pan-y pinch-zoom` on a scrolling
/// menu so the browser can arbitrate scrolling and zooming. The hook installs no
/// event handlers server-side.
pub fn use_menu_press(options: UseMenuPressOptions) -> UseMenuPress {
    #[cfg(target_arch = "wasm32")]
    {
        dom::use_controller(options)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = options;
        UseMenuPress {
            menu_ref: use_callback(|_| ()),
            trigger_ref: use_callback(|_| ()),
        }
    }
}

/// Whether a pointer activation from [`use_menu_press`] is being dispatched.
/// Check inside the click or activation handler, not after it returns. A press-model
/// click has `detail == 0`; that alone does not distinguish it from a keyboard click.
pub fn is_menu_press_activation() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        dom::is_menu_press_activation()
    }
    #[cfg(not(target_arch = "wasm32"))]
    false
}
