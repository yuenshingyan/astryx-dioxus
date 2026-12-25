use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::{EventHandler, MountedEvent, use_callback, use_drop, use_hook};
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Number, Object, Reflect, Set, WeakMap};
use web_sys::{Document, Element, Event, EventTarget, HtmlElement, MediaQueryList, Node, Window};

use super::InlineActions;
use crate::hooks::use_announce::{AnnouncePoliteness, Announcer};
use crate::tokenizer::focus::focus_without_scroll;
use crate::utils::dev_warning::dev_warn;

const ENTRY: &str = ":scope > .astryx-tokenizer__entry";
const LANE: &str = ":scope > .astryx-tokenizer__values";
const CONTROL: &str =
    ":scope > .astryx-tokenizer__entry > .astryx-tokenizer__values > [data-tokenizer-control]";
const OVERFLOW: &str = ".astryx-tokenizer__overflow";
const MENU: &str = ":scope > .astryx-tokenizer__menu";
const SHEET: &str = ":scope > .astryx-bottom-sheet";
const DIALOG: &str = ":scope > .astryx-tokenizer__menu [data-tokenizer-dialog]";
const COMPACT_TOUCH: &str =
    "(width < 768px) and (pointer: coarse), (height < 500px) and (pointer: coarse)";
const INTERACTIVE: &str = "a[href], button, input, textarea, select, summary, label, [tabindex], [contenteditable], [role=button], [role=link], [role=checkbox], .astryx-tokenizer__end";
const OBSERVED_ATTRIBUTES: &[&str] = &[
    "aria-activedescendant",
    "aria-hidden",
    "hidden",
    "open",
    "data-overflow",
    "data-tokenizer-adaptive",
    "data-tokenizer-empty-query",
    "data-tokenizer-sheet-closing",
    "data-tokenizer-sheet-warning",
];

thread_local! {
    static SHEET_WARNINGS: WeakMap = WeakMap::new();
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element, js_name = Element)]
    type MeasuredElement;
    #[wasm_bindgen(method, js_name = getBoundingClientRect)]
    fn rect(this: &MeasuredElement) -> Object;
    #[wasm_bindgen(method, js_name = scrollIntoView)]
    fn scroll(this: &MeasuredElement, options: &Object);

    type MutationObserver;
    #[wasm_bindgen(method, catch, js_name = observe)]
    fn observe_mutations(
        this: &MutationObserver,
        target: &Element,
        options: &Object,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(method, js_name = disconnect)]
    fn disconnect_mutations(this: &MutationObserver);

    type ResizeObserver;
    #[wasm_bindgen(method, js_name = observe)]
    fn observe_size(this: &ResizeObserver, target: &Element);
    #[wasm_bindgen(method, js_name = disconnect)]
    fn disconnect_size(this: &ResizeObserver);
}

pub(super) fn use_inline_controller(actions: Option<InlineActions>) -> EventHandler<MountedEvent> {
    let slot = use_hook(|| Rc::new(RefCell::new(None::<Controller>)));
    let cleanup = slot.clone();
    use_drop(move || {
        cleanup.borrow_mut().take();
    });
    use_callback(move |event: MountedEvent| {
        slot.borrow_mut().take();
        if let Some(root) = event.data().downcast::<Element>().cloned()
            && let Some(controller) = Controller::attach(root, actions)
        {
            let state = controller.state.clone();
            slot.replace(Some(controller));
            if let Some(control) = state.control()
                && control.tag_name() == "INPUT"
                && state.document.active_element().as_ref() == Some(&control)
            {
                state.report_focus();
            }
            state
                .announcer
                .prepare(&state.root, AnnouncePoliteness::Polite);
            state.sync();
        }
    })
}

struct Controller {
    state: Rc<State>,
    _listeners: Vec<Listener>,
    _observers: Option<Observers>,
}

struct State {
    root: Element,
    document: Document,
    view: Window,
    entry: Option<Element>,
    lane: Option<Element>,
    actions: Option<InlineActions>,
    announcer: Announcer,
    media: RefCell<Option<CompactMedia>>,
    frame: Cell<Option<i32>>,
    sync_callback: Closure<dyn FnMut(f64)>,
    last_focused: RefCell<Option<Element>>,
    previous_control: RefCell<Option<Element>>,
    previous_focus: RefCell<Option<Element>>,
    previous_dialog: RefCell<Option<Element>>,
    previous_option: RefCell<Option<Element>>,
    previous_busy: RefCell<Option<Element>>,
    previous_empty: RefCell<Option<(Element, String, Option<String>)>>,
    is_restoring: Cell<bool>,
    did_report_closed: Cell<bool>,
}

impl Controller {
    fn attach(root: Element, actions: Option<InlineActions>) -> Option<Self> {
        let document = root.owner_document()?;
        let view = document.default_view()?;
        let entry = query(&root, ENTRY);
        let lane = entry.as_ref().and_then(|entry| query(entry, LANE));
        let previous_control = query(&root, CONTROL);
        let state = Rc::new_cyclic(|current: &std::rc::Weak<State>| {
            let active = current.clone();
            State {
                root,
                view,
                entry,
                lane,
                actions,
                last_focused: RefCell::new(document.active_element()),
                document,
                announcer: Announcer::new(),
                media: RefCell::new(None),
                frame: Cell::new(None),
                sync_callback: Closure::<dyn FnMut(f64)>::own_aborting(move |_| {
                    if let Some(state) = active.upgrade() {
                        state.frame.set(None);
                        state.sync();
                    }
                }),
                previous_control: RefCell::new(previous_control),
                previous_focus: RefCell::new(None),
                previous_dialog: RefCell::new(None),
                previous_option: RefCell::new(None),
                previous_busy: RefCell::new(None),
                previous_empty: RefCell::new(None),
                is_restoring: Cell::new(false),
                did_report_closed: Cell::new(false),
            }
        });
        let mut listeners = vec![
            Listener::new(
                state.document.as_ref(),
                "pointerdown",
                true,
                &state,
                State::dismiss_outside,
            )?,
            Listener::new(
                state.document.as_ref(),
                "focusin",
                true,
                &state,
                State::focus_in,
            )?,
            Listener::new(state.root.as_ref(), "focusin", true, &state, |state, _| {
                state.schedule()
            })?,
            Listener::new(state.root.as_ref(), "focusout", true, &state, |state, _| {
                state.schedule()
            })?,
        ];
        if let Some(entry) = &state.entry {
            listeners.push(Listener::new(
                entry.as_ref(),
                "click",
                false,
                &state,
                State::entry_click,
            )?);
        }
        let observers = Observers::attach(&state);
        Some(Self {
            state,
            _listeners: listeners,
            _observers: observers,
        })
    }
}

impl State {
    fn report_focus(&self) {
        if let Some(actions) = &self.actions {
            actions.on_focus.call(());
        }
    }

    fn control(&self) -> Option<Element> {
        query(&self.root, CONTROL)
    }

    fn dismiss_outside(&self, event: &Event) {
        if let Some(actions) = &self.actions
            && attr_is(&self.root, "data-requested", "true")
            && !event
                .composed_path()
                .iter()
                .any(|node| node.eq(<Element as AsRef<JsValue>>::as_ref(&self.root)))
        {
            actions.on_dismiss.call(());
        }
    }

    fn focus_in(&self, event: &Event) {
        let target = event
            .target()
            .and_then(|node| node.dyn_into::<Element>().ok());
        self.last_focused.replace(target.clone());
        if !self.is_restoring.get()
            && let Some(target) = target
            && target.tag_name() == "INPUT"
            && self.control().as_ref() == Some(&target)
        {
            self.report_focus();
        }
        self.dismiss_outside(event);
    }

    fn entry_click(&self, event: &Event) {
        if !attr_is(&self.root, "data-presentation", "bottom-sheet")
            || attr_is(&self.root, "data-disabled", "true")
        {
            return;
        }
        if let Some(entry) = &self.entry {
            let entry: &JsValue = entry.as_ref();
            let has_interactive = event
                .composed_path()
                .iter()
                .take_while(|node| node != entry)
                .any(|node| {
                    node.dyn_ref::<Element>()
                        .is_some_and(|node| matches(node, INTERACTIVE))
                });
            if !has_interactive
                && let Some(node) = self
                    .control()
                    .and_then(|node| node.dyn_into::<HtmlElement>().ok())
            {
                node.click();
            }
        }
    }

    fn schedule(&self) {
        if self.frame.get().is_none() {
            self.frame.set(
                self.view
                    .request_animation_frame(self.sync_callback.as_ref().unchecked_ref())
                    .ok(),
            );
        }
    }

    fn sync_media(self: &Rc<Self>) {
        if attr_is(&self.root, "data-tokenizer-adaptive", "true") {
            if self.media.borrow().is_none()
                && let Some(media) = self.view.match_media(COMPACT_TOUCH).ok().flatten()
            {
                let change = Listener::new(media.as_ref(), "change", false, self, |state, _| {
                    state.report_compact()
                });
                self.media.replace(Some(CompactMedia {
                    media,
                    _change: change,
                    last: Cell::new(None),
                }));
                self.report_compact();
            }
        } else {
            self.media.borrow_mut().take();
        }
    }

    fn report_compact(&self) {
        let current = self.media.borrow().as_ref().and_then(|monitor| {
            let value = monitor.media.matches();
            (monitor.last.replace(Some(value)) != Some(value)).then_some(value)
        });
        if let (Some(is_compact), Some(actions)) = (current, &self.actions) {
            actions.on_compact.call(is_compact);
        }
    }

    fn sync(self: &Rc<Self>) {
        if !self.root.is_connected() {
            return;
        }
        self.sync_media();
        if let Some(warning) = self
            .root
            .get_attribute("data-tokenizer-sheet-warning")
            .filter(|text| !text.is_empty())
            && remember_warning(&self.view, &warning)
        {
            dev_warn(
                "Tokenizer",
                &format!("{warning} are ignored in bottom-sheet mode. Use popover to retain them."),
            );
        }
        let sheet = query(&self.root, SHEET).filter(|sheet| sheet.has_attribute("open"));
        let is_closed = self.root.has_attribute("data-tokenizer-sheet-closing") && sheet.is_none();
        if !self.did_report_closed.replace(is_closed)
            && is_closed
            && let Some(actions) = &self.actions
        {
            actions.on_sheet_closed.call(());
        }
        let control = self.control();
        self.sync_focus(control.as_ref());
        self.fit_tokens();
        self.sync_scroll(control.as_ref());
        let outcome = match sheet {
            Some(sheet) => query(&sheet, ".astryx-tokenizer__sheet-list"),
            None => query(&self.root, MENU),
        };
        self.sync_announcements(outcome.as_ref());
    }

    fn sync_focus(&self, control: Option<&Element>) {
        let previous = self.previous_control.replace(control.cloned());
        let body = self
            .document
            .body()
            .map(|body| body.unchecked_into::<Element>());
        let was_focused = *self.last_focused.borrow() == previous;
        if let Some(control) = control
            && previous.as_ref() != Some(control)
            && was_focused
            && self.document.active_element() == body
        {
            focus_without_scroll(control);
        }
        let dialog = query(&self.root, DIALOG);
        let previous_dialog = self.previous_dialog.replace(dialog.clone());
        if let Some(dialog) = dialog {
            if previous_dialog.as_ref() != Some(&dialog) {
                let active = self.document.active_element();
                self.previous_focus.replace(if active == body {
                    control.cloned()
                } else {
                    active
                });
                focus_without_scroll(&dialog);
            }
        } else if previous_dialog.is_some() {
            let previous = self.previous_focus.borrow_mut().take();
            if let Some(target) = previous
                .as_ref()
                .filter(|node| node.is_connected())
                .or(control)
            {
                self.is_restoring.set(true);
                focus_without_scroll(target);
                self.is_restoring.set(false);
            }
        }
    }

    fn sync_scroll(&self, control: Option<&Element>) {
        let option = control
            .and_then(|node| node.get_attribute("aria-activedescendant"))
            .and_then(|id| self.document.get_element_by_id(&id));
        let previous = self.previous_option.replace(option.clone());
        if let Some(option) = option
            && previous.as_ref() != Some(&option)
        {
            let options = Object::new();
            set_field(&options, "block", &"nearest".into());
            set_field(&options, "inline", &"nearest".into());
            option.unchecked_ref::<MeasuredElement>().scroll(&options);
        }
    }

    fn sync_announcements(&self, outcome: Option<&Element>) {
        let busy = outcome.and_then(|node| query(node, ":scope > [data-tokenizer-busy]"));
        let previous_busy = self.previous_busy.replace(busy.clone());
        if let Some(busy) = busy
            && previous_busy.as_ref() != Some(&busy)
        {
            let source = busy.clone();
            self.announcer.announce(
                &busy,
                rendered_text(busy.unchecked_ref()),
                AnnouncePoliteness::Polite,
                move || source.is_connected(),
            );
        }
        let empty = outcome
            .and_then(|node| query(node, ":scope > [data-tokenizer-empty]"))
            .map(|node| {
                let text = normalize_text(&rendered_text(node.unchecked_ref()));
                let query = node.get_attribute("data-tokenizer-empty-query");
                (node, text, query)
            });
        let previous_empty = self.previous_empty.replace(empty.clone());
        if empty != previous_empty
            && let Some((node, text, query)) = empty
            && !text.is_empty()
        {
            let source = node.clone();
            self.announcer
                .announce(&node, text, AnnouncePoliteness::Polite, move || {
                    source.is_connected()
                        && source.get_attribute("data-tokenizer-empty-query") == query
                });
        }
    }

    fn fit_tokens(&self) {
        let (Some(entry), Some(lane), Some(mode)) = (
            &self.entry,
            &self.lane,
            self.root.get_attribute("data-overflow"),
        ) else {
            return;
        };
        if mode.is_empty() {
            return;
        }
        let height = format!("{}px", measure(entry, "height"));
        if let Some(root) = self.root.dyn_ref::<HtmlElement>() {
            let _ = root
                .style()
                .set_property("--_tokenizer-entry-height", &height);
            if matches(entry, ":focus-within") {
                return;
            }
            if mode == "layer" {
                let _ = root
                    .style()
                    .set_property("--_tokenizer-rest-height", &height);
            }
        }
        let Some(indicator) =
            query(lane, OVERFLOW).and_then(|node| node.dyn_into::<HtmlElement>().ok())
        else {
            return;
        };
        let Ok(nodes) = lane.query_selector_all(":scope > .astryx-tokenizer__token") else {
            return;
        };
        let tokens = (0..nodes.length())
            .filter_map(|idx| nodes.item(idx))
            .map(|node| node.unchecked_into::<Element>())
            .collect::<Vec<_>>();
        let _ = lane.set_attribute("data-measuring", "true");
        let gap = self.numeric_style(lane, "column-gap");
        let reserve = query(lane, "input").map_or(0.0, |input| {
            self.numeric_style(&input, "font-size") * 4.0 + gap
        });
        let available = f64::from(lane.client_width()) - reserve;
        let widths = tokens
            .iter()
            .map(|token| measure(token, "width") + gap)
            .collect::<Vec<_>>();
        let mut visible = tokens.len();
        let mut used = widths.iter().sum::<f64>() - gap;
        if used > available {
            if indicator.hidden() {
                indicator.set_hidden(false);
            }
            while visible > 0 {
                visible -= 1;
                let label = format!("+ {} more", tokens.len() - visible);
                if indicator.text_content().as_deref() != Some(label.as_str()) {
                    indicator.set_text_content(Some(&label));
                }
                used -= widths[visible];
                let indicator_gap = if visible == 0 { 0.0 } else { gap };
                if used + indicator_gap + measure(indicator.unchecked_ref(), "width") <= available {
                    break;
                }
            }
        } else if !indicator.hidden() {
            indicator.set_hidden(true);
        }
        for (index, token) in tokens.iter().enumerate() {
            let _ = token.toggle_attribute_with_force("data-overflow-hidden", index >= visible);
        }
        let _ = lane.remove_attribute("data-measuring");
    }

    fn numeric_style(&self, node: &Element, property: &str) -> f64 {
        self.view
            .get_computed_style(node)
            .ok()
            .flatten()
            .and_then(|style| style.get_property_value(property).ok())
            .map_or(0.0, |value| {
                let parsed = Number::parse_float(&value);
                if parsed.is_nan() { 0.0 } else { parsed }
            })
    }
}

impl Drop for State {
    fn drop(&mut self) {
        if let Some(handle) = self.frame.take() {
            let _ = self.view.cancel_animation_frame(handle);
        }
    }
}

struct CompactMedia {
    media: MediaQueryList,
    _change: Option<Listener>,
    last: Cell<Option<bool>>,
}

struct Listener {
    target: EventTarget,
    kind: &'static str,
    is_capture: bool,
    callback: Closure<dyn FnMut(Event)>,
}

impl Listener {
    fn new(
        target: &EventTarget,
        kind: &'static str,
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
                kind,
                callback.as_ref().unchecked_ref(),
                is_capture,
            )
            .ok()?;
        Some(Self {
            target: target.clone(),
            kind,
            is_capture,
            callback,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.kind,
            self.callback.as_ref().unchecked_ref(),
            self.is_capture,
        );
    }
}

struct Observers {
    mutations: MutationObserver,
    resize: Option<ResizeObserver>,
    _on_mutation: Closure<dyn FnMut(Array)>,
    _on_resize: Closure<dyn FnMut()>,
}

impl Observers {
    fn attach(state: &Rc<State>) -> Option<Self> {
        let active = Rc::downgrade(state);
        let on_mutation = Closure::<dyn FnMut(Array)>::own_aborting(move |records: Array| {
            if records.iter().any(affects_layout)
                && let Some(state) = active.upgrade()
            {
                state.schedule();
            }
        });
        let mutations = observer(&state.view, "MutationObserver", on_mutation.as_ref())?
            .unchecked_into::<MutationObserver>();
        let options = Object::new();
        for flag in ["subtree", "childList", "characterData", "attributes"] {
            set_field(&options, flag, &JsValue::TRUE);
        }
        let names = OBSERVED_ATTRIBUTES
            .iter()
            .map(|name| JsValue::from_str(name))
            .collect::<Array>();
        set_field(&options, "attributeFilter", names.as_ref());
        mutations.observe_mutations(&state.root, &options).ok()?;
        let active = Rc::downgrade(state);
        let on_resize = Closure::<dyn FnMut()>::own_aborting(move || {
            if let Some(state) = active.upgrade() {
                state.schedule();
            }
        });
        let resize = observer(&state.view, "ResizeObserver", on_resize.as_ref())
            .map(|native| native.unchecked_into::<ResizeObserver>());
        if let Some(resize) = &resize {
            for node in state.entry.iter().chain(state.lane.iter()) {
                resize.observe_size(node);
            }
        }
        Some(Self {
            mutations,
            resize,
            _on_mutation: on_mutation,
            _on_resize: on_resize,
        })
    }
}

impl Drop for Observers {
    fn drop(&mut self) {
        self.mutations.disconnect_mutations();
        if let Some(resize) = &self.resize {
            resize.disconnect_size();
        }
    }
}

fn observer(view: &Window, name: &str, callback: &JsValue) -> Option<JsValue> {
    let constructor = Reflect::get(view.as_ref(), &name.into())
        .ok()?
        .dyn_into::<Function>()
        .ok()?;
    let args = Array::new();
    args.push(callback);
    Reflect::construct(&constructor, &args).ok()
}

fn remember_warning(view: &Window, warning: &str) -> bool {
    SHEET_WARNINGS.with(|windows| {
        let window = view.unchecked_ref::<Object>();
        let warnings = windows.get(window).dyn_into::<Set>().unwrap_or_else(|_| {
            let warnings = Set::new(&JsValue::UNDEFINED);
            windows.set(window, warnings.as_ref());
            warnings
        });
        let warning = JsValue::from_str(warning);
        if warnings.has(&warning) {
            return false;
        }
        warnings.add(&warning);
        true
    })
}

fn affects_layout(record: JsValue) -> bool {
    let target = Reflect::get(&record, &"target".into())
        .ok()
        .and_then(|node| node.dyn_into::<Node>().ok());
    target.is_none_or(|target| {
        !target
            .dyn_ref::<Element>()
            .is_some_and(|target| matches(target, OVERFLOW))
            && target
                .parent_element()
                .is_none_or(|parent| parent.closest(OVERFLOW).ok().flatten().is_none())
    })
}

fn query(root: &Element, selector: &str) -> Option<Element> {
    root.query_selector(selector).ok().flatten()
}

fn matches(node: &Element, selector: &str) -> bool {
    node.matches(selector).unwrap_or(false)
}

fn attr_is(node: &Element, name: &str, value: &str) -> bool {
    node.get_attribute(name).as_deref() == Some(value)
}

fn measure(node: &Element, dimension: &str) -> f64 {
    let bounds = node.unchecked_ref::<MeasuredElement>().rect();
    Reflect::get(&bounds, &dimension.into())
        .ok()
        .and_then(|value| value.as_f64())
        .unwrap_or(0.0)
}

fn set_field(target: &Object, key: &str, value: &JsValue) {
    let _ = Reflect::set(target, &key.into(), value);
}

fn rendered_text(node: &Node) -> String {
    if node.node_type() == Node::TEXT_NODE {
        return node.text_content().unwrap_or_default();
    }
    if node.dyn_ref::<Element>().is_none_or(|node| {
        node.dyn_ref::<HtmlElement>()
            .is_some_and(HtmlElement::hidden)
            || attr_is(node, "aria-hidden", "true")
    }) {
        return String::new();
    }
    let children = node.child_nodes();
    (0..children.length())
        .filter_map(|index| children.item(index))
        .map(|child| rendered_text(&child))
        .collect()
}

fn normalize_text(text: &str) -> String {
    // Keep the whitespace semantics of the pinned live-region controller.
    text.split(|ch: char| (ch.is_whitespace() && ch != '\u{85}') || ch == '\u{feff}')
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
