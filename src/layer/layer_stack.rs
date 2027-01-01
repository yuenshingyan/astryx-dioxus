// Adapted from Astryx Layer/layerStack.ts, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object};
use web_sys::{Document, Element, Event, KeyboardEvent, Node};

use crate::utils::ime::is_ime_key_event;
use crate::utils::node_type::{as_document, is_node};
use crate::utils::shared_realm::{realm_value, shared_key};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum EscapeBehavior {
    Close,
    Block,
}

// The realm stores only DOM values and callable Rust bridges, never Rust
// pointers. Independent WASM instances can therefore arbitrate the same stack.
#[derive(Clone)]
struct Stack(Array);

const ENTRY_DOCUMENT: u32 = 0;
const ENTRY_CONTAINER: u32 = 1;
const ENTRY_DEPTH: u32 = 2;
const ENTRY_BLOCKS: u32 = 3;
const ENTRY_PRESENT: u32 = 4;
const ENTRY_DISMISS: u32 = 5;
const ENTRY_ESCAPE_TARGET: u32 = 6;
const DOC_NODE: u32 = 0;
const DOC_COMPOSING: u32 = 1;
const DOC_KEYDOWN: u32 = 2;
const DOC_START: u32 = 3;
const DOC_END: u32 = 4;

impl Stack {
    fn new() -> Self {
        Self(realm_value(
            &shared_key("layer/layer-stack/state", 1),
            || Array::of2(Array::new().as_ref(), Array::new().as_ref()),
            |value| {
                let state = value.dyn_into::<Array>().ok()?;
                (state.length() == 2
                    && Array::is_array(&state.get(0))
                    && Array::is_array(&state.get(1)))
                .then_some(state)
            },
        ))
    }

    fn entries(&self) -> Array {
        self.0.get(0).unchecked_into()
    }

    fn documents(&self) -> Array {
        self.0.get(1).unchecked_into()
    }

    fn entry_document(entry: &Array) -> Option<Document> {
        let value = entry.get(ENTRY_DOCUMENT);
        (!value.is_null_or_undefined()).then(|| value.unchecked_into())
    }

    fn start_listening(&self, doc: &Document) -> Option<()> {
        let documents = self.documents();
        if documents.iter().any(|record| {
            Object::is(
                &record.unchecked_into::<Array>().get(DOC_NODE),
                doc.as_ref(),
            )
        }) {
            return Some(());
        }
        let record = Array::new();
        record.set(DOC_NODE, doc.clone().into());
        record.set(DOC_COMPOSING, JsValue::FALSE);
        let stack = self.clone();
        let owner = doc.clone();
        let keydown = Closure::<dyn Fn(Event)>::own_aborting(move |event: Event| {
            // The listener's own document is reliable even across realms.
            stack.dispatch(event.unchecked_ref(), &owner);
        });
        let start_record = record.clone();
        let start = Closure::<dyn Fn(Event)>::own_aborting(move |_| {
            start_record.set(DOC_COMPOSING, JsValue::TRUE);
        });
        let end_record = record.clone();
        let end = Closure::<dyn Fn(Event)>::own_aborting(move |_| {
            end_record.set(DOC_COMPOSING, JsValue::FALSE);
        });
        record.set(DOC_KEYDOWN, keydown.into_js_value());
        record.set(DOC_START, start.into_js_value());
        record.set(DOC_END, end.into_js_value());
        for (name, slot, capture) in DOCUMENT_LISTENERS {
            if doc
                .add_event_listener_with_callback_and_bool(
                    name,
                    record.get(slot).unchecked_ref(),
                    capture,
                )
                .is_err()
            {
                remove_listeners(doc, &record);
                return None;
            }
        }
        documents.push(&record);
        Some(())
    }

    fn stop_if_unused(&self, doc: &Document) {
        if self
            .entries()
            .iter()
            .any(|entry| Self::entry_document(entry.unchecked_ref()).as_ref() == Some(doc))
        {
            return;
        }
        let documents = self.documents();
        let Some(index) = documents.iter().position(|record| {
            Object::is(
                &record.unchecked_into::<Array>().get(DOC_NODE),
                doc.as_ref(),
            )
        }) else {
            return;
        };
        let record: Array = documents.get(index as u32).unchecked_into();
        remove_at(&documents, index as u32);
        remove_listeners(doc, &record);
    }

    fn is_text_composing(&self) -> bool {
        self.documents().iter().any(|record| {
            record
                .unchecked_into::<Array>()
                .get(DOC_COMPOSING)
                .is_truthy()
        })
    }

    fn top(&self, doc: &Document, event: Option<&KeyboardEvent>) -> Option<Array> {
        let mut candidates = Vec::new();
        let mut greatest_depth = 0.0;
        // Copy the entry list before calling presence predicates.
        let entries: Vec<_> = self.entries().iter().collect();
        for entry in entries {
            let entry: Array = entry.unchecked_into();
            if Self::entry_document(&entry).as_ref() != Some(doc) {
                continue;
            }
            let depth = entry.get(ENTRY_DEPTH).as_f64().unwrap_or_default();
            let present: Function = entry.get(ENTRY_PRESENT).unchecked_into();
            if depth < greatest_depth
                || !present
                    .call0(&JsValue::UNDEFINED)
                    .is_ok_and(|value| value.is_truthy())
            {
                continue;
            }
            let target_filter = entry.get(ENTRY_ESCAPE_TARGET);
            if let Some(event) = event
                && target_filter.is_function()
                && !target_filter
                    .unchecked_ref::<Function>()
                    .call1(&JsValue::UNDEFINED, event.as_ref())
                    .is_ok_and(|value| value.is_truthy())
            {
                continue;
            }
            if depth > greatest_depth {
                candidates.clear();
                greatest_depth = depth;
            }
            let node: Element = entry.get(ENTRY_CONTAINER).unchecked_into();
            candidates.push((entry, node));
        }
        // Registration order is stable throughout one active lifetime. At the
        // greatest depth, discard ancestors before choosing the newest leaf.
        candidates
            .iter()
            .rev()
            .find(|(_, node)| {
                !candidates
                    .iter()
                    .any(|(_, other)| node != other && node.contains(Some(other.as_ref())))
            })
            .map(|(entry, _)| entry.clone())
    }

    fn dispatch(&self, event: &KeyboardEvent, doc: &Document) {
        if event.key() != "Escape" {
            return;
        }
        let is_ime = is_ime_key_event(event);
        if !is_ime && event.default_prevented() {
            return;
        }
        let Some(top) = self.top(doc, (!is_ime).then_some(event)) else {
            return;
        };
        if !is_ime && !top.get(ENTRY_BLOCKS).is_truthy() {
            let dismiss: Function = top.get(ENTRY_DISMISS).unchecked_into();
            let _ = dismiss.call0(&JsValue::UNDEFINED);
        }
        event.prevent_default();
    }
}

const DOCUMENT_LISTENERS: [(&str, u32, bool); 4] = [
    ("keydown", DOC_KEYDOWN, false),
    ("compositionstart", DOC_START, true),
    ("compositionend", DOC_END, true),
    ("blur", DOC_END, true),
];

fn remove_listeners(doc: &Document, record: &Array) {
    for (name, slot, capture) in DOCUMENT_LISTENERS {
        let callback = record.get(slot);
        let _ = doc.remove_event_listener_with_callback_and_bool(
            name,
            callback.unchecked_ref(),
            capture,
        );
    }
    // Break the record/closure cycle as soon as the final layer leaves.
    record.set_length(0);
}

fn remove_at(array: &Array, index: u32) {
    for offset in index..array.length().saturating_sub(1) {
        array.set(offset, array.get(offset + 1));
    }
    array.set_length(array.length().saturating_sub(1));
}

pub(crate) fn dispatch_layer_escape_keydown(event: &KeyboardEvent) {
    let doc = event
        .target()
        .and_then(|target| {
            // No realm-dependent instanceof check: the target may be in an iframe.
            as_document(&target).cloned().or_else(|| {
                is_node(target.as_ref())
                    .then(|| target.unchecked_ref::<Node>().owner_document())
                    .flatten()
            })
        })
        .or_else(|| web_sys::window()?.document());
    if let Some(doc) = doc {
        Stack::new().dispatch(event, &doc);
    }
}

pub(super) struct Registration {
    stack: Stack,
    entry: Array,
}

impl Registration {
    pub(super) fn new(
        root: &Element,
        depth: usize,
        behavior: EscapeBehavior,
        is_present: &Function,
        dismiss: &Function,
        escape_target: Option<&Function>,
    ) -> Option<Self> {
        let stack = Stack::new();
        let entry = Array::new();
        entry.set(ENTRY_PRESENT, is_present.clone().into());
        entry.set(ENTRY_DISMISS, dismiss.clone().into());
        if let Some(escape_target) = escape_target {
            entry.set(ENTRY_ESCAPE_TARGET, escape_target.clone().into());
        }
        let registration = Self { stack, entry };
        registration.configure(root, depth, behavior)?;
        registration.stack.entries().push(&registration.entry);
        Some(registration)
    }

    pub(super) fn configure(
        &self,
        root: &Element,
        depth: usize,
        behavior: EscapeBehavior,
    ) -> Option<()> {
        let previous = Stack::entry_document(&self.entry);
        let doc = root
            .owner_document()
            .or_else(|| web_sys::window()?.document())?;
        if previous.as_ref() != Some(&doc) {
            self.stack.start_listening(&doc)?;
            self.entry.set(ENTRY_DOCUMENT, doc.into());
            if let Some(previous) = previous {
                self.stack.stop_if_unused(&previous);
            }
        }
        self.entry.set(ENTRY_CONTAINER, root.clone().into());
        self.entry.set(ENTRY_DEPTH, JsValue::from_f64(depth as f64));
        self.entry.set(
            ENTRY_BLOCKS,
            JsValue::from_bool(behavior == EscapeBehavior::Block),
        );
        Some(())
    }

    pub(super) fn is_topmost(&self) -> bool {
        Stack::entry_document(&self.entry)
            .and_then(|doc| self.stack.top(&doc, None))
            .as_ref()
            == Some(&self.entry)
    }

    pub(super) fn should_dismiss_on_close_request(&self) -> bool {
        !self.stack.is_text_composing() && self.is_topmost()
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        let entries = self.stack.entries();
        if let Some(index) = entries
            .iter()
            .position(|entry| Object::is(&entry, &self.entry))
        {
            remove_at(&entries, index as u32);
        }
        if let Some(doc) = Stack::entry_document(&self.entry) {
            self.stack.stop_if_unused(&doc);
        }
    }
}
