use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Function, JsString, Reflect};
use web_sys::{Event, EventTarget, Window};

use super::super::browser::{Listener, after_event, call, construct, get, set};

pub(in super::super) fn recognition_constructor(view: &Window) -> Option<Function> {
    browser_constructor(view, "SpeechRecognition", "webkitSpeechRecognition")
}

pub(in super::super) fn browser_constructor(
    view: &Window,
    name: &str,
    fallback: &str,
) -> Option<Function> {
    let constructor = get(view.as_ref(), name);
    if constructor.is_undefined() || constructor.is_null() {
        get(view.as_ref(), fallback).dyn_into().ok()
    } else {
        constructor.dyn_into().ok()
    }
}

pub(in super::super) fn new_recognizer(
    constructor: &Function,
    language: &str,
) -> Result<EventTarget, JsValue> {
    let recognition = construct(constructor, &[])?;
    set(&recognition, "lang", &language.into())?;
    set(&recognition, "continuous", &JsValue::TRUE)?;
    set(&recognition, "interimResults", &JsValue::TRUE)?;
    Ok(recognition.unchecked_into())
}

pub(in super::super) struct Phrase {
    pub(in super::super) index: u32,
    pub(in super::super) text: JsString,
    pub(in super::super) is_final: bool,
}

pub(in super::super) fn phrases(event: &Event) -> impl Iterator<Item = Phrase> + use<> {
    let results = get(event.as_ref(), "results");
    let count = get(&results, "length").as_f64().unwrap_or_default() as u32;
    (0..count).map(move |index| {
        let result = Reflect::get_u32(&results, index).unwrap_or(JsValue::UNDEFINED);
        let alternative = Reflect::get_u32(&result, 0).unwrap_or(JsValue::UNDEFINED);
        let text = get(&alternative, "transcript")
            .dyn_into()
            .unwrap_or_else(|_| JsString::from(""));
        Phrase {
            index,
            text,
            is_final: get(&result, "isFinal").as_bool() == Some(true),
        }
    })
}

pub(super) enum RecognitionUpdate {
    Ready,
    Listening,
    Interim(String),
    Final(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SessionPhase {
    Active,
    Stopping,
}

struct Session {
    id: u64,
    recognizer: EventTarget,
    finalized: HashSet<u32>,
    phase: SessionPhase,
    listeners: Vec<Listener>,
}

impl Session {
    fn finish(mut self, should_abort: bool) {
        self.listeners.clear();
        if should_abort {
            let _ = call(self.recognizer.as_ref(), "abort", &[]);
        }
    }
}

pub(super) struct SpeechController {
    constructor: Function,
    language: RefCell<String>,
    session: RefCell<Option<Session>>,
    next_id: Cell<u64>,
    is_disposed: Cell<bool>,
    update: Callback<RecognitionUpdate>,
}

impl SpeechController {
    pub(super) fn new(language: String, update: Callback<RecognitionUpdate>) -> Option<Rc<Self>> {
        Some(Rc::new(Self {
            constructor: recognition_constructor(&web_sys::window()?)?,
            language: RefCell::new(language),
            session: RefCell::default(),
            next_id: Cell::new(0),
            is_disposed: Cell::new(false),
            update,
        }))
    }

    pub(super) fn set_language(&self, language: String) {
        self.language.replace(language);
    }

    pub(super) fn toggle(self: &Rc<Self>) {
        if self.is_disposed.get() {
            return;
        }
        let active = {
            let mut slot = self.session.borrow_mut();
            match slot.as_mut() {
                Some(session) if session.phase == SessionPhase::Stopping => return,
                Some(session) => {
                    session.phase = SessionPhase::Stopping;
                    Some((session.id, session.recognizer.clone()))
                }
                None => None,
            }
        };
        if let Some((id, recognizer)) = active {
            if call(recognizer.as_ref(), "stop", &[]).is_err() {
                self.finish(id, true);
            }
        } else if self.start().is_err() {
            self.publish(RecognitionUpdate::Ready);
        }
    }

    fn start(self: &Rc<Self>) -> Result<(), JsValue> {
        let id = self.next_id.get();
        self.next_id.set(id.wrapping_add(1));
        let recognizer = new_recognizer(&self.constructor, &self.language.borrow())?;
        let mut listeners = Vec::new();
        for name in ["start", "result", "error", "end"] {
            let weak = Rc::downgrade(self);
            listeners.push(Listener::new(&recognizer, name, false, move |event| {
                let Some(controller) = weak
                    .upgrade()
                    .filter(|controller| controller.is_current(id))
                else {
                    return;
                };
                match name {
                    "start" => controller.publish(RecognitionUpdate::Listening),
                    "result" => controller.result(&event),
                    "error" => controller.finish(id, true),
                    _ => controller.finish(id, false),
                }
            })?);
        }
        self.session.replace(Some(Session {
            id,
            recognizer: recognizer.clone(),
            finalized: HashSet::new(),
            phase: SessionPhase::Active,
            listeners,
        }));
        if call(recognizer.as_ref(), "start", &[]).is_err() {
            self.finish(id, true);
        }
        Ok(())
    }

    fn is_current(&self, id: u64) -> bool {
        !self.is_disposed.get()
            && self
                .session
                .borrow()
                .as_ref()
                .is_some_and(|session| session.id == id)
    }

    fn result(self: &Rc<Self>, event: &Event) {
        let mut interim = Vec::new();
        let mut finalized = Vec::new();
        {
            let mut slot = self.session.borrow_mut();
            let Some(session) = slot.as_mut() else { return };
            for phrase in phrases(event) {
                let text = phrase.text.trim();
                if text.length() == 0 {
                    continue;
                }
                if !phrase.is_final {
                    interim.push(String::from(text));
                } else if session.finalized.insert(phrase.index) {
                    finalized.push(String::from(text));
                }
            }
        }
        self.publish(RecognitionUpdate::Interim(interim.join(" ")));
        for text in finalized {
            self.publish(RecognitionUpdate::Final(text));
        }
    }

    fn finish(self: &Rc<Self>, id: u64, should_abort: bool) {
        if !self.is_current(id) {
            return;
        }
        if let Some(session) = self.session.take() {
            session.finish(should_abort);
        }
        self.publish(RecognitionUpdate::Ready);
    }

    fn publish(self: &Rc<Self>, update: RecognitionUpdate) {
        let weak = Rc::downgrade(self);
        after_event(move || {
            if let Some(controller) = weak
                .upgrade()
                .filter(|controller| !controller.is_disposed.get())
            {
                controller.update.call(update);
            }
        });
    }

    pub(super) fn dispose(&self) {
        self.is_disposed.set(true);
        if let Some(session) = self.session.take() {
            session.finish(true);
        }
    }
}

impl Drop for SpeechController {
    fn drop(&mut self) {
        self.dispose();
    }
}
