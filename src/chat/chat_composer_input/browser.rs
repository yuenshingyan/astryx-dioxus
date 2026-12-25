use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Function, JsString, Object};
use web_sys::{Event, EventTarget, HtmlElement, HtmlInputElement, KeyboardEvent, Window};

use super::super::browser::{Listener, after_event, call, construct, get, set};
use super::InputCommand;

#[derive(Default)]
struct History {
    entries: Vec<JsString>,
    index: Option<usize>,
    saved_draft: Option<JsString>,
}

pub(super) struct ComposerInput {
    view: Window,
    input: HtmlElement,
    files: HtmlInputElement,
    history: RefCell<History>,
    is_composing: Cell<bool>,
    listeners: RefCell<Vec<Listener>>,
    submit: Callback<String>,
    paste: Callback<String>,
}

impl ComposerInput {
    pub(super) fn mount(
        id: &str,
        file_id: &str,
        submit: Callback<String>,
        paste: Callback<String>,
    ) -> Option<Rc<Self>> {
        let view = web_sys::window()?;
        let doc = view.document()?;
        let input = doc.get_element_by_id(id)?.dyn_into().ok()?;
        let files = doc.get_element_by_id(file_id)?.dyn_into().ok()?;
        let controller = Rc::new(Self {
            view,
            input,
            files,
            history: RefCell::default(),
            is_composing: Cell::new(false),
            listeners: RefCell::default(),
            submit,
            paste,
        });
        // The caller's Dioxus key handler runs at the renderer root before this listener.
        controller
            .listen(doc.as_ref(), "keydown", Self::keydown)
            .ok()?;
        for (name, handler) in [
            (
                "compositionstart",
                Self::composition_start as fn(&Rc<Self>, Event),
            ),
            ("compositionend", Self::composition_end),
            ("paste", Self::paste),
            ("dragover", Self::dragover),
            ("drop", Self::drop_files),
        ] {
            controller
                .listen(controller.input.as_ref(), name, handler)
                .ok()?;
        }
        Some(controller)
    }

    fn listen(
        self: &Rc<Self>,
        target: &EventTarget,
        name: &'static str,
        handler: fn(&Rc<Self>, Event),
    ) -> Result<(), JsValue> {
        let weak = Rc::downgrade(self);
        self.listeners
            .borrow_mut()
            .push(Listener::new(target, name, false, move |event| {
                if let Some(controller) = weak.upgrade() {
                    handler(&controller, event);
                }
            })?);
        Ok(())
    }

    fn defer(self: &Rc<Self>, task: impl FnOnce(&Self) + 'static) {
        let weak = Rc::downgrade(self);
        after_event(move || {
            if let Some(controller) = weak.upgrade().filter(|c| c.input.is_connected()) {
                task(&controller);
            }
        });
    }

    pub(super) fn enqueue(self: &Rc<Self>, command: InputCommand, text: String) {
        self.defer(move |controller| controller.apply(command, &text));
    }

    fn is_disabled(&self) -> bool {
        get(self.input.as_ref(), "disabled")
            .as_bool()
            .unwrap_or(false)
    }

    fn selection(&self) -> Option<(u32, u32, JsString)> {
        let input = self.input.as_ref();
        let start = get(input, "selectionStart").as_f64()? as u32;
        let end = get(input, "selectionEnd").as_f64()? as u32;
        Some((start, end, get(input, "value").dyn_into().ok()?))
    }

    fn apply(&self, command: InputCommand, text: &str) {
        if self.is_disabled() {
            return;
        }
        if command == InputCommand::Focus {
            let _ = self.input.focus();
            return;
        }
        if text.is_empty() {
            return;
        }
        let Some((start, end, value)) = self.selection() else {
            return;
        };
        let is_dictation = command == InputCommand::Dictation;
        let needs_space_before = is_dictation && start > 0 && !is_space(&value, start - 1);
        let needs_space_after = is_dictation && end < value.length() && !is_space(&value, end);
        let text = format!(
            "{}{text}{}",
            if needs_space_before { " " } else { "" },
            if needs_space_after { " " } else { "" }
        );
        if call(
            self.input.as_ref(),
            "setRangeText",
            &[text.into(), start.into(), end.into(), "end".into()],
        )
        .is_ok()
        {
            let _ = self.dispatch(self.input.as_ref(), "input");
        }
    }

    fn dispatch(&self, target: &EventTarget, name: &str) -> Result<(), JsValue> {
        let constructor: Function = get(self.view.as_ref(), "Event").dyn_into()?;
        let options = Object::new();
        set(options.as_ref(), "bubbles", &JsValue::TRUE)?;
        let event = construct(&constructor, &[name.into(), options.into()])?;
        target.dispatch_event(event.unchecked_ref())?;
        Ok(())
    }

    fn composition_start(self: &Rc<Self>, _: Event) {
        self.is_composing.set(true);
    }

    fn composition_end(self: &Rc<Self>, _: Event) {
        self.is_composing.set(false);
    }

    fn keydown(self: &Rc<Self>, event: Event) {
        let Ok(event) = event.dyn_into::<KeyboardEvent>() else {
            return;
        };
        if event.target().as_ref() != Some(self.input.as_ref())
            || event.default_prevented()
            || self.is_disabled()
            || self.is_composing.get()
            || event.is_composing()
            || event.key_code() == 229
        {
            return;
        }
        let has_history = self.input.get_attribute("data-history").as_deref() == Some("true");
        let key = event.key();
        if key == "Enter"
            && !event.shift_key()
            && self.input.get_attribute("data-submit").as_deref() == Some("true")
        {
            event.prevent_default();
            let Ok(value) = get(self.input.as_ref(), "value").dyn_into::<JsString>() else {
                return;
            };
            let text = value.trim();
            if text.length() == 0 || event.repeat() {
                return;
            }
            let mut history = self.history.borrow_mut();
            if has_history {
                history.entries.push(text.clone());
            }
            history.index = None;
            history.saved_draft = None;
            self.defer(move |controller| controller.submit.call(String::from(text)));
        } else if has_history
            && matches!(key.as_str(), "ArrowUp" | "ArrowDown")
            && !event.shift_key()
            && !event.ctrl_key()
            && !event.meta_key()
            && !event.alt_key()
        {
            self.recall(&event, key == "ArrowUp");
        }
    }

    fn recall(&self, event: &KeyboardEvent, is_previous: bool) {
        let Some((start, end, value)) = self.selection() else {
            return;
        };
        let is_boundary = if is_previous {
            start == 0
        } else {
            end == value.length()
        };
        let is_all_selected = start == 0 && end == value.length();
        if !is_boundary || (start != end && !is_all_selected) {
            return;
        }
        let next = {
            let mut history = self.history.borrow_mut();
            if history.entries.is_empty() || (!is_previous && history.index.is_none()) {
                return;
            }
            event.prevent_default();
            let index = match history.index {
                None => {
                    history.saved_draft = Some(value);
                    history.entries.len() - 1
                }
                Some(index) if is_previous => index.saturating_sub(1),
                Some(index) => index + 1,
            };
            if index == history.entries.len() {
                history.index = None;
                history.saved_draft.take()
            } else {
                history.index = Some(index);
                history.entries.get(index).cloned()
            }
        };
        if let Some(next) = next
            && set(self.input.as_ref(), "value", next.as_ref()).is_ok()
        {
            let _ = self.dispatch(self.input.as_ref(), "input");
            let _ = call(self.input.as_ref(), "select", &[]);
        }
    }

    fn paste(self: &Rc<Self>, event: Event) {
        event.prevent_default();
        let transfer = get(event.as_ref(), "clipboardData");
        if self.is_disabled() || transfer.is_null() || transfer.is_undefined() {
            return;
        }
        let files = get(&transfer, "files");
        if file_count(&files) != 0 {
            let _ = self.relay_files(&files);
        } else if let Some(text) = call(&transfer, "getData", &["text/plain".into()])
            .ok()
            .and_then(|text| text.as_string())
        {
            self.defer(move |controller| controller.paste.call(text));
        }
    }

    fn dragover(self: &Rc<Self>, event: Event) {
        let types = get(&get(event.as_ref(), "dataTransfer"), "types");
        if call(&types, "includes", &["Files".into()])
            .ok()
            .and_then(|result| result.as_bool())
            == Some(true)
        {
            event.prevent_default();
        }
    }

    fn drop_files(self: &Rc<Self>, event: Event) {
        let files = get(&get(event.as_ref(), "dataTransfer"), "files");
        if file_count(&files) == 0 {
            return;
        }
        event.prevent_default();
        if !self.is_disabled() {
            let _ = self.relay_files(&files);
        }
    }

    fn relay_files(&self, files: &JsValue) -> Result<(), JsValue> {
        let constructor: Function = get(self.view.as_ref(), "DataTransfer").dyn_into()?;
        let transfer = construct(&constructor, &[])?;
        let items = get(&transfer, "items");
        for index in 0..file_count(files) {
            call(&items, "add", &[call(files, "item", &[index.into()])?])?;
        }
        // Retain the native File objects so Dioxus supplies the same FileData handles.
        set(self.files.as_ref(), "files", &get(&transfer, "files"))?;
        let result = self.dispatch(self.files.as_ref(), "change");
        self.files.set_value("");
        result
    }
}

fn file_count(files: &JsValue) -> u32 {
    get(files, "length").as_f64().unwrap_or_default() as u32
}

fn is_space(value: &JsString, index: u32) -> bool {
    matches!(value.char_code_at(index) as u16,
        0x0009..=0x000D | 0x0020 | 0x00A0 | 0x1680 | 0x2000..=0x200A | 0x2028 | 0x2029 | 0x202F | 0x205F | 0x3000 | 0xFEFF)
}
