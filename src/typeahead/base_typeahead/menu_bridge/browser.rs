use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::{
    CopyValue, EventHandler, ReadableExt, WritableExt, use_callback, use_drop, use_hook,
};
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Object, Reflect};
use web_sys::{
    Document, Element, Event, EventTarget, FocusEvent, FocusOptions, HtmlElement, HtmlInputElement,
    Node, Window,
};

use super::{MenuCommand, Mount};

const DIALOG: &str = "[data-astryx-typeahead-dialog]";
const INPUT: &str = ":scope > .astryx-typeahead__value > input[role=combobox]";
const TOKEN_ACTION: &str =
    ":scope > .astryx-typeahead__value > .astryx-typeahead__token[data-actionable] button";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element, js_name = Element)]
    type MenuElement;

    #[wasm_bindgen(method, structural, catch)]
    fn focus(this: &MenuElement, options: &FocusOptions) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, js_name = scrollIntoView)]
    fn scroll(this: &MenuElement, options: &Object);
}

pub(super) fn use_menu_bridge() -> (CopyValue<Option<Controller>>, EventHandler<Mount>) {
    let mut controller = use_hook(|| CopyValue::new(None::<Controller>));
    use_drop(move || controller.set(None));
    let mount = use_callback(move |(event, on_focus, on_outside): Mount| {
        controller.set(None);
        if let Some(root) = event.data().downcast::<Element>().cloned()
            && let Some(next) = Controller::attach(root, on_focus, on_outside)
        {
            let state = next.state.clone();
            controller.set(Some(next));
            state.initial_focus();
        }
    });
    (controller, mount)
}

pub(super) fn command(controller: CopyValue<Option<Controller>>, command: MenuCommand) {
    let state = controller
        .peek()
        .as_ref()
        .map(|controller| controller.state.clone());
    if let Some(state) = state {
        state.command(command);
    }
}

pub(super) struct Controller {
    state: Rc<State>,
    _listeners: Vec<Listener>,
}

struct State {
    root: Element,
    document: Document,
    view: Window,
    input: Option<HtmlInputElement>,
    opener: RefCell<Option<Element>>,
    last_outside_dialog: RefCell<Option<Element>>,
    is_restoring: Cell<bool>,
    focus_frame: RefCell<Option<Frame>>,
    scroll_frame: RefCell<Option<Frame>>,
    on_focus: EventHandler<()>,
    on_outside: EventHandler<()>,
}

impl Controller {
    fn attach(
        root: Element,
        on_focus: EventHandler<()>,
        on_outside: EventHandler<()>,
    ) -> Option<Self> {
        let document = root.owner_document()?;
        let state = Rc::new(State {
            view: document.default_view()?,
            input: query(&root, INPUT).and_then(|node| node.dyn_into().ok()),
            last_outside_dialog: RefCell::new(document.active_element()),
            root,
            document,
            opener: RefCell::new(None),
            is_restoring: Cell::new(false),
            focus_frame: RefCell::new(None),
            scroll_frame: RefCell::new(None),
            on_focus,
            on_outside,
        });
        let mut listeners = vec![
            Listener::new(
                state.document.as_ref(),
                "pointerdown",
                true,
                &state,
                State::pointer_outside,
            )?,
            Listener::new(
                state.document.as_ref(),
                "focusin",
                false,
                &state,
                State::track_focus,
            )?,
            Listener::new(
                state.root.as_ref(),
                "focusout",
                false,
                &state,
                State::focus_outside,
            )?,
        ];
        if let Some(input) = &state.input {
            listeners.push(Listener::new(
                input.as_ref(),
                "focus",
                false,
                &state,
                |state, _| state.report_focus(),
            )?);
        }
        Some(Self {
            state,
            _listeners: listeners,
        })
    }
}

impl State {
    fn initial_focus(&self) {
        if let Some(input) = &self.input {
            if self.document.active_element().as_ref() == Some(input.unchecked_ref::<Element>()) {
                self.report_focus();
            } else if input.get_attribute("data-typeahead-autofocus").as_deref() == Some("true") {
                if let Some(action) = self.token_action() {
                    if let Some(action) = action.dyn_ref::<HtmlElement>() {
                        let _ = action.focus();
                    }
                } else {
                    let _ = input.focus();
                }
            }
        }
    }

    fn token_action(&self) -> Option<Element> {
        query(&self.root, TOKEN_ACTION)
    }

    fn primary(&self) -> Option<Element> {
        self.token_action().or_else(|| {
            self.input
                .as_ref()
                .map(|node| node.clone().unchecked_into())
        })
    }

    fn is_dialog(&self) -> bool {
        self.root.get_attribute("data-menu").as_deref() == Some("dialog")
    }

    fn is_closed_token(&self) -> bool {
        !self.root.has_attribute("data-menu") && self.token_action().is_some()
    }

    fn report_focus(&self) {
        if !self.is_restoring.get() {
            self.on_focus.call(());
        }
    }

    fn track_focus(&self, event: &Event) {
        if let Some(target) = event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok())
            && target.closest(DIALOG).ok().flatten().is_none()
        {
            self.last_outside_dialog.replace(Some(target));
        }
    }

    fn pointer_outside(&self, event: &Event) {
        if self.is_closed_token()
            || (!self.root.has_attribute("data-menu")
                && !self.contains(self.document.active_element().as_ref()))
            || event
                .composed_path()
                .iter()
                .any(|node| node.eq(<Element as AsRef<JsValue>>::as_ref(&self.root)))
        {
            return;
        }
        if self.is_dialog() {
            event.prevent_default();
        }
        self.on_outside.call(());
    }

    fn contains(&self, target: Option<&Element>) -> bool {
        self.root
            .contains(target.map(|target| target.unchecked_ref::<Node>()))
    }

    fn focus_outside(&self, event: &Event) {
        if self.is_restoring.get() || self.is_dialog() || self.is_closed_token() {
            return;
        }
        if let Some(target) = event
            .dyn_ref::<FocusEvent>()
            .and_then(FocusEvent::related_target)
            && target
                .dyn_ref::<Node>()
                .is_none_or(|target| !self.root.contains(Some(target)))
        {
            self.on_outside.call(());
        }
    }

    fn restore_focus(&self, target: Option<&Element>) {
        let was_restoring = self.is_restoring.replace(true);
        if let Some(node) = target {
            focus_without_scroll(node);
        }
        self.is_restoring.set(was_restoring);
    }

    fn command(self: &Rc<Self>, command: MenuCommand) {
        match command {
            MenuCommand::Capture => {
                let active = self.document.active_element();
                let is_inside_dialog = query(&self.root, DIALOG).is_some_and(|dialog| {
                    dialog.contains(active.as_ref().map(|node| node.unchecked_ref::<Node>()))
                });
                self.opener.replace(if is_inside_dialog {
                    self.last_outside_dialog.borrow().clone()
                } else {
                    active
                });
            }
            MenuCommand::Dialog => {
                if let Some(dialog) = query(&self.root, DIALOG) {
                    self.focus_frame.borrow_mut().take();
                    if self.opener.borrow().is_none() {
                        self.opener
                            .replace(self.last_outside_dialog.borrow().clone());
                    }
                    focus_without_scroll(&query(&dialog, "[autofocus]").unwrap_or(dialog));
                }
            }
            MenuCommand::Restore => {
                let opener = self.opener.borrow_mut().take();
                self.queue(&self.focus_frame, move |state| {
                    if state.is_dialog() {
                        return;
                    }
                    let target = opener
                        .as_ref()
                        .filter(|node| {
                            node.is_connected()
                                && state
                                    .input
                                    .as_ref()
                                    .is_none_or(|input| *node != input.unchecked_ref::<Element>())
                                && state
                                    .document
                                    .body()
                                    .as_ref()
                                    .is_none_or(|body| *node != body.unchecked_ref::<Element>())
                        })
                        .cloned()
                        .or_else(|| state.primary());
                    state.restore_focus(target.as_ref());
                });
            }
            MenuCommand::Primary => self.queue(&self.focus_frame, |state| {
                if !state.is_dialog() {
                    state.restore_focus(state.primary().as_ref());
                }
            }),
            MenuCommand::Select => {
                if let Some(input) = &self.input {
                    self.restore_focus(Some(input.unchecked_ref()));
                    input.select();
                }
            }
            MenuCommand::Scroll => self.queue(&self.scroll_frame, |state| {
                if let Some(option) = state
                    .input
                    .as_ref()
                    .and_then(|input| input.get_attribute("aria-activedescendant"))
                    .and_then(|id| state.document.get_element_by_id(&id))
                {
                    let options = Object::new();
                    let _ = Reflect::set(
                        &options,
                        &JsValue::from_str("block"),
                        &JsValue::from_str("nearest"),
                    );
                    option.unchecked_ref::<MenuElement>().scroll(&options);
                }
            }),
        }
    }

    fn queue(
        self: &Rc<Self>,
        slot: &RefCell<Option<Frame>>,
        action: impl FnOnce(&State) + 'static,
    ) {
        slot.borrow_mut().take();
        let active = Rc::downgrade(self);
        let mut action = Some(action);
        let callback = Closure::<dyn FnMut(f64)>::own_aborting(move |_| {
            if let Some(action) = action.take()
                && let Some(state) = active.upgrade()
                && state.root.is_connected()
            {
                action(&state);
            }
        });
        if let Ok(handle) = self
            .view
            .request_animation_frame(callback.as_ref().unchecked_ref())
        {
            slot.replace(Some(Frame {
                handle,
                view: self.view.clone(),
                _callback: callback,
            }));
        }
    }
}

fn query(root: &Element, selector: &str) -> Option<Element> {
    root.query_selector(selector).ok().flatten()
}

fn focus_without_scroll(node: &Element) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = node.unchecked_ref::<MenuElement>().focus(&options);
}

struct Listener {
    target: EventTarget,
    event: &'static str,
    is_capture: bool,
    callback: Closure<dyn FnMut(Event)>,
}

impl Listener {
    fn new(
        target: &EventTarget,
        event: &'static str,
        is_capture: bool,
        state: &Rc<State>,
        action: impl Fn(&State, &Event) + 'static,
    ) -> Option<Self> {
        let active = Rc::downgrade(state);
        let callback = Closure::<dyn FnMut(Event)>::own_aborting(move |event| {
            if let Some(state) = active.upgrade() {
                action(&state, &event);
            }
        });
        target
            .add_event_listener_with_callback_and_bool(
                event,
                callback.as_ref().unchecked_ref(),
                is_capture,
            )
            .ok()?;
        Some(Self {
            target: target.clone(),
            event,
            is_capture,
            callback,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.event,
            self.callback.as_ref().unchecked_ref(),
            self.is_capture,
        );
    }
}

struct Frame {
    handle: i32,
    view: Window,
    _callback: Closure<dyn FnMut(f64)>,
}

impl Drop for Frame {
    fn drop(&mut self) {
        let _ = self.view.cancel_animation_frame(self.handle);
    }
}
