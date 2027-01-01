// Adapted from Astryx hooks/useClickableContainer.ts. See THIRD_PARTY_NOTICES.md.
use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::AttributeValue;
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use web_sys::Element;

/// Nested controls own their activation, including marked nested containers.
#[cfg(target_arch = "wasm32")]
pub(crate) const INTERACTIVE_SELECTORS: &str = "button,a,input,select,textarea,[role=button],[role=link],[role=checkbox],[role=radio],[role=switch],[role=tab],[role=menuitem],[role=option],[role=combobox],[role=listbox],[role=slider],[role=spinbutton],[data-pressable-container]";

// The native-event example also includes this file via `#[path]`.
#[cfg(target_arch = "wasm32")]
#[path = "use_clickable_container/dom.rs"]
mod dom;

/// A mounted element reference for [`use_clickable_container`].
#[derive(Clone, Default)]
pub struct ClickableContainerRef {
    #[cfg(target_arch = "wasm32")]
    element: Rc<RefCell<Option<Element>>>,
}

impl ClickableContainerRef {
    /// Bind the primary native control from its `onmounted` handler.
    pub fn mount(&self, event: MountedEvent) {
        #[cfg(target_arch = "wasm32")]
        {
            *self.element.borrow_mut() = event.data().downcast::<Element>().cloned();
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = event;
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn element(&self) -> Option<Element> {
        self.element.borrow().clone()
    }
}

/// Create a stable ref for the surface or its primary native control.
pub fn use_clickable_container_ref() -> ClickableContainerRef {
    use_hook(ClickableContainerRef::default)
}

/// Options for a surface that may contain independently interactive controls.
#[derive(Clone)]
pub struct UseClickableContainerOptions {
    /// Required surface ref, bound by the returned `on_mounted` handler.
    pub container_ref: ClickableContainerRef,
    /// Optional primary control inside the surface. Bind it with `mount`.
    pub interactive_ref: Option<ClickableContainerRef>,
    /// Surface callback. It can prevent subsequent navigation.
    pub on_click: Option<EventHandler<MouseEvent>>,
    /// Destination. Without a callback or destination, activate the primary control.
    pub href: Option<String>,
    /// `_blank` requests a new tab. For other named targets, set the target on the primary anchor too.
    pub target: Option<String>,
    /// Whether the surface is inert. Independent controls retain their own behavior.
    pub is_disabled: bool,
}

impl UseClickableContainerOptions {
    /// Start with an enabled surface and no action or destination.
    pub fn new(container_ref: ClickableContainerRef) -> Self {
        Self {
            container_ref,
            interactive_ref: None,
            on_click: None,
            href: None,
            target: None,
            is_disabled: false,
        }
    }
}

/// Bindings to attach to the same surface element.
#[derive(Clone, Copy)]
pub struct UseClickableContainer {
    /// Attach to `onmounted` to bind and mark the surface.
    pub on_mounted: EventHandler<MountedEvent>,
    /// Attach to `onclick` for clicks outside nested interactive controls.
    pub on_click: EventHandler<MouseEvent>,
    /// Attach to `onmouseup` for middle-click navigation.
    pub on_mouse_up: EventHandler<MouseEvent>,
    /// Attach to `onpointerdown` to end a nested control's parent touch paint when registered.
    pub on_pointer_down: EventHandler<PointerEvent>,
}

/// Make the surface around a named control clickable without taking over independent controls.
///
/// The surface has no role, tab stop or visual styles of its own. Give its primary
/// button or anchor an accessible name, and configure that control's disabled
/// behavior separately. Use `ClickableCard` or `SelectableCard` for standard
/// cards, and just a native button or anchor for a single interactive element.
/// See the upstream `Core/Hooks/useClickableContainer` story for the full
/// headless press-feedback, overlay and focus-outline recipe.
pub fn use_clickable_container(options: UseClickableContainerOptions) -> UseClickableContainer {
    #[cfg(target_arch = "wasm32")]
    {
        dom::use_bindings(options)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        UseClickableContainer {
            on_mounted: EventHandler::new(move |event| options.container_ref.mount(event)),
            on_click: EventHandler::new(|_| {}),
            on_mouse_up: EventHandler::new(|_| {}),
            on_pointer_down: EventHandler::new(|_| {}),
        }
    }
}

pub(crate) type NativeOwner = ClickableContainerRef;

/// Adapt a native mounted ref without selecting a renderer for host rendering.
pub(crate) fn use_native_owner() -> (NativeOwner, EventHandler<MountedEvent>) {
    let owner = use_clickable_container_ref();
    let mounted_owner = owner.clone();
    (
        owner,
        EventHandler::new(move |event| mounted_owner.mount(event)),
    )
}

/// Keep previously installed declarative event slots until the root unmounts.
/// Active caller payloads are unchanged; removed callbacks are dropped, leaving
/// only an inert listener so the renderer cannot remove retained event ownership.
pub(crate) fn use_retained_event_attributes(mut attributes: Vec<Attribute>) -> Vec<Attribute> {
    let names = use_hook(|| Rc::new(RefCell::new(Vec::<&'static str>::new())));
    let mut names = names.borrow_mut();
    for attribute in &attributes {
        if matches!(attribute.value, AttributeValue::Listener(_))
            && !names.contains(&attribute.name)
        {
            names.push(attribute.name);
        }
    }
    for name in names.iter().copied() {
        if let Some(attribute) = attributes
            .iter_mut()
            .find(|attribute| attribute.name == name)
        {
            if matches!(attribute.value, AttributeValue::None) {
                attribute.value = AttributeValue::listener(|_: Event<PlatformEventData>| {});
            }
        } else {
            attributes.push(Attribute::new(
                name,
                AttributeValue::listener(|_: Event<PlatformEventData>| {}),
                None,
                false,
            ));
        }
    }
    // Dynamic spreads are diffed positionally. Keep all remembered event names
    // in stable trailing slots, including when a caller removes and restores one.
    attributes.sort_by_key(|attribute| {
        names
            .iter()
            .position(|name| *name == attribute.name)
            .map_or(0, |index| index + 1)
    });
    attributes
}

/// Native event boundary. No renderer or DOM is required for host rendering.
#[cfg(target_arch = "wasm32")]
pub(crate) mod native {
    use std::any::Any;
    use std::cell::RefCell;
    use std::iter::successors;
    use std::rc::Rc;

    use dioxus::html::geometry::{ClientPoint, ElementPoint, PagePoint, ScreenPoint};
    use dioxus::html::input_data::{MouseButton, MouseButtonSet, decode_mouse_button_set};
    use dioxus::html::{HasMouseData, Modifiers};
    use dioxus::prelude::*;
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};
    use web_sys::js_sys::{Function, Object, Reflect, TypeError};
    use web_sys::{
        Document, Element, Event as DomEvent, EventTarget, HtmlElement, MouseEvent as DomMouseEvent,
    };

    use super::INTERACTIVE_SELECTORS;
    pub(crate) use crate::layer::layer_surface_press::is_layer_surface;
    use crate::private_attributes::layer_root::closest_layer_root;
    use crate::utils::safe_url::is_safe_url;

    fn define_current_target(
        event: &Object,
        key: &JsValue,
        descriptor: &Object,
    ) -> Result<(), JsValue> {
        if Reflect::define_property(event, key, descriptor)? {
            Ok(())
        } else {
            Err(TypeError::new("The event currentTarget descriptor cannot be changed").into())
        }
    }

    /// React's callback-local owner adapted over the SAME original DOM event.
    /// Ordinary callers must retain their original Dioxus Event metadata. The
    /// exact prior own descriptor (or absence) is restored after the callback,
    /// including nested scopes and native callback exceptions. No target/trust/event
    /// reconstruction or renderer-private access is involved.
    pub fn with_current_target(
        event: &DomEvent,
        owner: &Element,
        callback: impl FnOnce() + 'static,
    ) -> Result<(), JsValue> {
        let mut callback = Some(callback);
        let callback = Closure::wrap(Box::new(move || {
            if let Some(callback) = callback.take() {
                callback();
            }
        }) as Box<dyn FnMut()>);
        let target: &Object = event.unchecked_ref();
        let key = JsValue::from_str("currentTarget");
        let previous = Reflect::get_own_property_descriptor(target, &key)?;
        let owner = owner.clone();
        // The native descriptor owns this Rust getter if caller code makes it
        // nonconfigurable. Browser GC, not the local stack, then owns its lifetime.
        let getter = Closure::<dyn Fn() -> Element>::new(move || owner.clone()).into_js_value();
        let descriptor = Object::new();
        Reflect::set(
            &descriptor,
            &JsValue::from_str("configurable"),
            &JsValue::TRUE,
        )?;
        Reflect::set(&descriptor, &JsValue::from_str("get"), &getter)?;
        define_current_target(target, &key, &descriptor)?;
        let result = callback
            .as_ref()
            .unchecked_ref::<Function>()
            .call0(&JsValue::UNDEFINED);
        if previous.is_undefined() {
            if !Reflect::delete_property(target, &key)? {
                return Err(TypeError::new(
                    "The event currentTarget descriptor cannot be restored",
                )
                .into());
            }
        } else {
            define_current_target(target, &key, previous.unchecked_ref())?;
        }
        result.map(|_| ())
    }

    /// The original event remains downcastable, including during capture.
    pub struct NativeMouseData(pub DomMouseEvent);

    impl HasMouseData for NativeMouseData {
        fn as_any(&self) -> &dyn Any {
            &self.0
        }
    }
    impl InteractionLocation for NativeMouseData {
        fn client_coordinates(&self) -> ClientPoint {
            ClientPoint::new(self.0.client_x().into(), self.0.client_y().into())
        }
        fn page_coordinates(&self) -> PagePoint {
            PagePoint::new(self.0.page_x().into(), self.0.page_y().into())
        }
        fn screen_coordinates(&self) -> ScreenPoint {
            ScreenPoint::new(self.0.screen_x().into(), self.0.screen_y().into())
        }
    }
    impl InteractionElementOffset for NativeMouseData {
        fn element_coordinates(&self) -> ElementPoint {
            ElementPoint::new(self.0.offset_x().into(), self.0.offset_y().into())
        }
    }
    impl ModifiersInteraction for NativeMouseData {
        fn modifiers(&self) -> Modifiers {
            let mut modifiers = Modifiers::empty();
            modifiers.set(Modifiers::ALT, self.0.alt_key());
            modifiers.set(Modifiers::CONTROL, self.0.ctrl_key());
            modifiers.set(Modifiers::META, self.0.meta_key());
            modifiers.set(Modifiers::SHIFT, self.0.shift_key());
            modifiers
        }
    }
    impl PointerInteraction for NativeMouseData {
        fn trigger_button(&self) -> Option<MouseButton> {
            Some(MouseButton::from_web_code(self.0.button()))
        }
        fn held_buttons(&self) -> MouseButtonSet {
            decode_mouse_button_set(self.0.buttons())
        }
    }

    /// New Dioxus metadata isolates capture caller cancellation from child handlers.
    /// This never reconstructs or redispatches the native event.
    pub fn mouse_event(event: &DomMouseEvent) -> MouseEvent {
        let wrapped = Event::new(
            Rc::new(MouseData::new(NativeMouseData(event.clone()))),
            event.bubbles(),
        );
        if event.default_prevented() {
            wrapped.prevent_default();
        }
        wrapped
    }

    /// Apply ordinary callback cancellation synchronously at the native boundary.
    /// Capture policies may instead inspect this metadata and defer cancellation.
    pub fn apply_cancellation<T: ?Sized>(event: &Event<T>, native: &DomEvent) {
        if !event.default_action_enabled() {
            native.prevent_default();
        }
        if !event.propagates() {
            native.stop_propagation();
        }
    }

    /// Walk only as far as the owning surface, ignoring read-only controls.
    pub fn has_interactive_ancestor(target: &Element, root: &Element) -> bool {
        let mut current = Some(target.clone());
        while let Some(element) = current {
            if element == *root || element.tag_name() == "BODY" {
                break;
            }
            if (element.matches(INTERACTIVE_SELECTORS).unwrap_or(false)
                && element.get_attribute("aria-readonly").as_deref() != Some("true"))
                || is_layer_surface(&element)
                || closest_layer_root(&element).is_some_and(|layer| layer == element)
            {
                return true;
            }
            current = element.parent_element();
        }
        false
    }

    /// A selection outside this surface does not suppress its action.
    pub fn has_text_selection(root: &Element) -> bool {
        root.owner_document()
            .and_then(|doc| doc.get_selection().ok().flatten())
            .is_some_and(|selection| {
                !selection.is_collapsed() && root.contains(selection.anchor_node().as_ref())
            })
    }

    /// Shared click rule; component-specific callback ordering stays caller-owned.
    pub fn allows_activation(event: &DomMouseEvent, root: &Element, is_disabled: bool) -> bool {
        !is_disabled
            && !has_text_selection(root)
            && event
                .target()
                .and_then(|target| target.dyn_into::<Element>().ok())
                .is_some_and(|target| !has_interactive_ancestor(&target, root))
    }

    /// Source-prescribed no-callback delegation to the owning native button.
    /// This is a native activation, not transport for a reconstructed Rust callback.
    pub fn delegate_action(event: &DomMouseEvent, interactive: &HtmlElement) {
        let options = web_sys::MouseEventInit::new();
        options.set_bubbles(event.bubbles());
        options.set_cancelable(event.cancelable());
        options.set_ctrl_key(event.ctrl_key());
        options.set_meta_key(event.meta_key());
        options.set_shift_key(event.shift_key());
        options.set_alt_key(event.alt_key());
        options.set_button(event.button());
        if let Ok(delegated) = DomMouseEvent::new_with_mouse_event_init_dict("click", &options) {
            let _ = interactive.dispatch_event(&delegated);
            event.stop_propagation();
        }
    }

    pub(super) fn opens_new_tab(event: &DomMouseEvent, target: Option<&str>) -> bool {
        event.button() == 1 || target == Some("_blank") || event.ctrl_key() || event.meta_key()
    }

    /// Select the source-prescribed navigation sink only after shared URL acceptance.
    /// Middle clicks open separately and never delegate or invoke an action callback.
    pub fn navigate(
        event: &DomMouseEvent,
        href: &str,
        target: Option<&str>,
        interactive: Option<&HtmlElement>,
    ) {
        if !is_safe_url(href) || (event.button() != 1 && event.default_prevented()) {
            return;
        }
        if opens_new_tab(event, target) {
            if let Some(window) = web_sys::window() {
                let _ = window.open_with_url_and_target_and_features(href, "_blank", "noopener");
            }
        } else if let Some(interactive) = interactive {
            interactive.click();
        } else if let Some(window) = web_sys::window() {
            let _ = window.location().set_href(href);
        }
    }

    /// Owns a native listener and removes it before releasing its Rust closure.
    pub struct NativeListener {
        target: EventTarget,
        name: String,
        is_capture: bool,
        callback: Closure<dyn Fn(DomEvent)>,
    }

    impl NativeListener {
        /// Register a synchronous original-event listener at any native boundary.
        pub fn new(
            target: &EventTarget,
            name: &str,
            is_capture: bool,
            callback: impl Fn(DomEvent) + 'static,
        ) -> Result<Self, wasm_bindgen::JsValue> {
            let callback = Closure::wrap(Box::new(callback) as Box<dyn Fn(DomEvent)>);
            target.add_event_listener_with_callback_and_bool(
                name,
                callback.as_ref().unchecked_ref(),
                is_capture,
            )?;
            Ok(Self {
                target: target.clone(),
                name: name.into(),
                is_capture,
                callback,
            })
        }
    }
    impl Drop for NativeListener {
        fn drop(&mut self) {
            let _ = self.target.remove_event_listener_with_callback_and_bool(
                &self.name,
                self.callback.as_ref().unchecked_ref(),
                self.is_capture,
            );
        }
    }

    /// Mount-time listener resource; callbacks update without listener churn.
    /// Call once per event kind in a stable hook order and put the returned handler
    /// on the root's onmounted. Drop removes the listener, including capture listeners.
    pub fn use_native_listener(
        selector: String,
        name: &'static str,
        is_capture: bool,
        callback: EventHandler<DomEvent>,
    ) -> EventHandler<MountedEvent> {
        use_native_event_listener(
            selector,
            name,
            is_capture,
            Rc::new(move |event| callback.call(event)),
        )
    }

    /// Reentrant native transport, used when a handler synchronously delegates a
    /// click. The callback slot is cloned before invocation, never borrowed across
    /// application code or native dispatch. No event classification policy is added.
    pub fn use_native_event_listener(
        selector: String,
        name: &'static str,
        is_capture: bool,
        callback: Rc<dyn Fn(DomEvent)>,
    ) -> EventHandler<MountedEvent> {
        let callback_slot = use_hook(|| Rc::new(RefCell::new(callback.clone())));
        *callback_slot.borrow_mut() = callback;
        let mut listener = use_signal(|| None::<NativeListener>);
        use_drop(move || {
            listener.write().take();
        });
        EventHandler::new(move |_| {
            listener.write().take();
            let root = web_sys::window()
                .and_then(|window| window.document())
                .and_then(|doc| doc.query_selector(&selector).ok().flatten());
            if let Some(root) = root {
                let callback_slot = callback_slot.clone();
                let installed =
                    NativeListener::new(root.as_ref(), name, is_capture, move |event| {
                        let callback = callback_slot.borrow().clone();
                        callback(event);
                    });
                if let Ok(installed) = installed {
                    listener.set(Some(installed));
                }
            }
        })
    }

    type NativeCallbackSlot = Rc<RefCell<Rc<dyn Fn(DomEvent)>>>;

    #[derive(Clone)]
    struct DocumentRegistration {
        token: Rc<()>,
        root: Element,
        callback: NativeCallbackSlot,
    }
    struct DocumentListenerGroup {
        document: Document,
        name: &'static str,
        is_capture: bool,
        registrations: Rc<RefCell<Vec<DocumentRegistration>>>,
        listener: NativeListener,
    }
    thread_local! {
        static DOCUMENT_LISTENERS: RefCell<Vec<DocumentListenerGroup>> = const { RefCell::new(Vec::new()) };
    }
    struct DocumentSubscription {
        document: Document,
        name: &'static str,
        is_capture: bool,
        token: Rc<()>,
    }
    impl Drop for DocumentSubscription {
        fn drop(&mut self) {
            DOCUMENT_LISTENERS.with(|groups| {
                let mut groups = groups.borrow_mut();
                let Some(index) = groups.iter().position(|group| {
                    group.document == self.document
                        && group.name == self.name
                        && group.is_capture == self.is_capture
                }) else {
                    return;
                };
                let is_empty = {
                    let mut registrations = groups[index].registrations.borrow_mut();
                    registrations
                        .retain(|registration| !Rc::ptr_eq(&registration.token, &self.token));
                    registrations.is_empty()
                };
                if is_empty {
                    let DocumentListenerGroup { listener, .. } = groups.remove(index);
                    drop(listener);
                }
            });
        }
    }
    fn subscribe_document(
        root: Element,
        name: &'static str,
        is_capture: bool,
        callback: NativeCallbackSlot,
    ) -> Result<DocumentSubscription, JsValue> {
        let document = root
            .owner_document()
            .ok_or_else(|| JsValue::from_str("Native event owner has no document"))?;
        let token = Rc::new(());
        DOCUMENT_LISTENERS.with(|groups| {
            let mut groups = groups.borrow_mut();
            let index = if let Some(index) = groups.iter().position(|group| {
                group.document == document && group.name == name && group.is_capture == is_capture
            }) {
                index
            } else {
                let registrations = Rc::new(RefCell::new(Vec::<DocumentRegistration>::new()));
                let routed = registrations.clone();
                let listener =
                    NativeListener::new(document.as_ref(), name, is_capture, move |event| {
                        let mut ordered = routed.borrow().clone();
                        // A containment-only comparator has non-transitive ties
                        // for unrelated roots. Depth orders every ancestor before
                        // its descendants, even with interleaved registrations.
                        ordered.sort_by_cached_key(|registration| {
                            successors(registration.root.parent_element(), |element| {
                                element.parent_element()
                            })
                            .count()
                        });
                        if !is_capture {
                            ordered.reverse();
                        }
                        for registration in ordered {
                            let is_active = routed
                                .borrow()
                                .iter()
                                .any(|active| Rc::ptr_eq(&active.token, &registration.token));
                            if is_active {
                                let callback = registration.callback.borrow().clone();
                                callback(event.clone());
                            }
                        }
                    })?;
                let index = groups.len();
                groups.push(DocumentListenerGroup {
                    document: document.clone(),
                    name,
                    is_capture,
                    registrations,
                    listener,
                });
                index
            };
            groups[index]
                .registrations
                .borrow_mut()
                .push(DocumentRegistration {
                    token: token.clone(),
                    root,
                    callback,
                });
            Ok(DocumentSubscription {
                document,
                name,
                is_capture,
                token,
            })
        })
    }

    /// A shared owner-document boundary using the REAL mounted element's document.
    /// Attach the returned handler to the owning root's onmounted. Capture routes
    /// parent-before-child (bubble routes child-before-parent), independently of
    /// mount order. Every callback decides its own event/policy applicability.
    /// No borrow survives application code; dropped subscriptions are skipped
    /// even within an in-flight dispatch. Last drop removes the native listener.
    pub fn use_native_document_listener(
        name: &'static str,
        is_capture: bool,
        callback: Rc<dyn Fn(DomEvent)>,
    ) -> EventHandler<MountedEvent> {
        let slot = use_hook(|| Rc::new(RefCell::new(callback.clone())));
        *slot.borrow_mut() = callback;
        let mut subscription = use_signal(|| None::<DocumentSubscription>);
        use_drop(move || {
            subscription.write().take();
        });
        EventHandler::new(move |event: MountedEvent| {
            subscription.write().take();
            if let Some(root) = event.data().downcast::<Element>().cloned()
                && let Ok(installed) = subscribe_document(root, name, is_capture, slot.clone())
            {
                subscription.set(Some(installed));
            }
        })
    }
}
