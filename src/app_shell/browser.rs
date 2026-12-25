use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Document, Element, Event, FocusOptions, HtmlElement, MouseEvent, Window};

use crate::hooks::scroll_keyboard_delegation::ScrollKeyboardDelegation;
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::node_type::is_html_element;
use crate::utils::shared_resize_observer::{ResizeSubscription, observe_resize};

const HEADER_HEIGHT: &str = "--_app-shell-header-height";

#[wasm_bindgen]
extern "C" {
    type MutationObserver;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);

    type HeaderElement;

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn rect(this: &HeaderElement) -> HeaderRect;

    type HeaderRect;

    #[wasm_bindgen(method, getter, structural)]
    fn height(this: &HeaderRect) -> f64;
}

pub(super) fn use_shell_browser(report: Signal<Option<(u16, bool)>>) -> EventHandler<MountedEvent> {
    let binding = use_hook(|| Rc::new(RefCell::new(None::<ShellBinding>)));
    let cleanup = binding.clone();
    use_drop(move || {
        cleanup.borrow_mut().take();
    });
    use_callback(move |event: MountedEvent| {
        binding.borrow_mut().take();
        if let Some(root) = event.data().downcast::<Element>() {
            let next = ShellBinding::attach(root, report);
            *binding.borrow_mut() = next;
        }
    })
}

struct ShellBinding {
    observer: MutationObserver,
    _changes: Closure<dyn Fn()>,
    _listeners: [InputSubscription; 2],
    _delegation: Option<ScrollKeyboardDelegation>,
    _state: Rc<ShellState>,
}

impl ShellBinding {
    fn attach(root: &Element, report: Signal<Option<(u16, bool)>>) -> Option<Self> {
        let owner = root.get_attribute("data-astryx-shell")?;
        let main = root
            .query_selector(&format!("[data-astryx-shell-scroll=\"{owner}\"]"))
            .ok()??;
        let skip = root
            .query_selector(":scope > .astryx-app-shell-skip")
            .ok()??;
        let inner = root
            .query_selector(":scope > .astryx-layout > .astryx-layout__inner")
            .ok()??;
        let document = root.owner_document()?;
        let view = document.default_view()?;
        let state = Rc::new(ShellState {
            root: root.clone().dyn_into().ok()?,
            inner,
            document,
            view,
            drawer_id: format!("{owner}-drawer"),
            report,
            width: Cell::new(None),
            query: RefCell::new(None),
            header: RefCell::new(None),
        });
        let main_target = main.clone();
        let skip_listener = listen_input(
            skip.as_ref(),
            "click",
            move |event| {
                if let Some(mouse) = event.dyn_ref::<MouseEvent>()
                    && !event.default_prevented()
                    && !mouse.meta_key()
                    && !mouse.ctrl_key()
                    && !mouse.shift_key()
                    && !mouse.alt_key()
                {
                    focus_without_scroll(&main_target);
                }
                Ok(())
            },
            InputListenerOptions::default(),
        )
        .ok()?;
        let delegation = ScrollKeyboardDelegation::attach(&main, None);
        let opener = Rc::downgrade(&state);
        let drawer_listener = listen_input(
            root.as_ref(),
            "click",
            move |event| {
                if let Some(state) = opener.upgrade() {
                    state.focus_drawer_opener(&event);
                }
                Ok(())
            },
            InputListenerOptions {
                is_capture: true,
                ..InputListenerOptions::default()
            },
        )
        .ok()?;
        let changed = Rc::downgrade(&state);
        let changes = Closure::own_aborting(move || {
            if let Some(state) = changed.upgrade() {
                state.sync_query();
                state.sync_header();
            }
        });
        let constructor: Function = Reflect::get(state.view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let observer: MutationObserver =
            Reflect::construct(&constructor, &Array::of1(changes.as_js_value()))
                .ok()?
                .unchecked_into();
        let binding = Self {
            observer,
            _changes: changes,
            _listeners: [skip_listener, drawer_listener],
            _delegation: delegation,
            _state: state.clone(),
        };
        let attributes = Object::new();
        Reflect::set(&attributes, &"attributes".into(), &JsValue::TRUE).ok()?;
        let filter = Array::of2(&"data-height".into(), &"data-mobile-width".into());
        Reflect::set(&attributes, &"attributeFilter".into(), filter.as_ref()).ok()?;
        binding.observer.observe(root, &attributes).ok()?;
        let children = Object::new();
        Reflect::set(&children, &"childList".into(), &JsValue::TRUE).ok()?;
        binding.observer.observe(&state.inner, &children).ok()?;
        state.sync_query();
        state.sync_header();
        Some(binding)
    }
}

impl Drop for ShellBinding {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

struct ShellState {
    root: HtmlElement,
    inner: Element,
    document: Document,
    view: Window,
    drawer_id: String,
    report: Signal<Option<(u16, bool)>>,
    width: Cell<Option<u16>>,
    query: RefCell<Option<InputSubscription>>,
    header: RefCell<Option<Header>>,
}

struct Header {
    element: Element,
    _resize: Option<ResizeSubscription>,
}

impl ShellState {
    fn focus_drawer_opener(&self, event: &Event) {
        let trigger = event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok())
            .and_then(|target| target.closest("button[aria-controls]").ok().flatten());
        let Some(trigger) = trigger else { return };
        if trigger.get_attribute("aria-controls").as_deref() != Some(self.drawer_id.as_str()) {
            return;
        }
        // Safari need not focus a clicked button. Give the dialog its opener before
        // the trigger handler toggles it, without moving the page.
        if self
            .document
            .get_element_by_id(&self.drawer_id)
            .is_some_and(|drawer| {
                Reflect::get(drawer.as_ref(), &"open".into()).is_ok_and(|open| open.is_falsy())
            })
            && self.document.active_element().as_ref() != Some(&trigger)
        {
            focus_without_scroll(&trigger);
        }
    }

    fn sync_query(&self) {
        let width = self
            .root
            .get_attribute("data-mobile-width")
            .and_then(|width| width.parse::<u16>().ok());
        if self.width.replace(width) == width {
            return;
        }
        self.query.borrow_mut().take();
        let Some(width) = width else { return };
        let Some(query) = self
            .view
            .match_media(&format!("(width < {width}px)"))
            .ok()
            .flatten()
        else {
            return;
        };
        let report = self.report;
        let current = query.clone();
        *self.query.borrow_mut() = listen_input(
            query.as_ref(),
            "change",
            move |_| {
                publish_width(report, width, current.matches());
                Ok(())
            },
            InputListenerOptions::default(),
        )
        .ok();
        publish_width(report, width, query.matches());
    }

    fn sync_header(&self) {
        let next = (self.root.get_attribute("data-height").as_deref() == Some("auto"))
            .then(|| {
                self.inner
                    .query_selector(":scope > .astryx-app-shell-header")
                    .ok()
                    .flatten()
            })
            .flatten();
        if self.header.borrow().as_ref().map(|header| &header.element) == next.as_ref() {
            return;
        }
        self.header.borrow_mut().take();
        let Some(element) = next else {
            let _ = self.root.style().remove_property(HEADER_HEIGHT);
            return;
        };
        let root = self.root.clone();
        let measured = element.clone();
        let callback = Rc::new(move |_| {
            let height = measured.unchecked_ref::<HeaderElement>().rect().height();
            let _ = root
                .style()
                .set_property(HEADER_HEIGHT, &format!("{height}px"));
        });
        let resize = observe_resize(&element, callback, false);
        *self.header.borrow_mut() = Some(Header {
            element,
            _resize: resize,
        });
    }
}

impl Drop for ShellState {
    fn drop(&mut self) {
        if self.header.get_mut().take().is_some() {
            let _ = self.root.style().remove_property(HEADER_HEIGHT);
        }
    }
}

fn publish_width(mut report: Signal<Option<(u16, bool)>>, width: u16, is_mobile: bool) {
    let next = Some((width, is_mobile));
    if *report.peek() != next {
        report.set(next);
    }
}

fn focus_without_scroll(target: &Element) {
    if is_html_element(target.as_ref()) {
        let target = target.unchecked_ref::<HtmlElement>();
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = target.focus_with_options(&options);
    }
}
