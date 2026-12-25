use std::cell::RefCell;
use std::collections::{HashMap, hash_map::Entry};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Document, Element as DomElement, Node};

use super::HighlightSupport;

// These structural bindings use the mounted code element's realm, which can
// differ from the global one when a web renderer is mounted in another document.
#[wasm_bindgen]
extern "C" {
    type MutationObserver;
    type HighlightRegistry;
    type Highlight;
    type Range;
    type Text;

    #[wasm_bindgen(extends = Document, js_name = Document)]
    type RangeDocument;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(
        this: &MutationObserver,
        target: &DomElement,
        options: &Object,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);

    #[wasm_bindgen(method, structural)]
    fn get(this: &HighlightRegistry, name: &str) -> JsValue;
    #[wasm_bindgen(method, structural)]
    fn set(this: &HighlightRegistry, name: &str, highlight: &Highlight);
    #[wasm_bindgen(method, structural, js_name = delete)]
    fn delete_highlight(this: &HighlightRegistry, name: &str);

    #[wasm_bindgen(method, structural)]
    fn add(this: &Highlight, range: &Range);
    #[wasm_bindgen(method, structural, js_name = delete)]
    fn delete_range(this: &Highlight, range: &Range);
    #[wasm_bindgen(method, getter, structural)]
    fn size(this: &Highlight) -> u32;

    #[wasm_bindgen(method, structural, catch, js_name = createRange)]
    fn create_range(this: &RangeDocument) -> Result<Range, JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = setStart)]
    fn set_start(this: &Range, node: &Node, offset: u32) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = setEnd)]
    fn set_end(this: &Range, node: &Node, offset: u32) -> Result<(), JsValue>;
    #[wasm_bindgen(method, getter, structural)]
    fn length(this: &Text) -> u32;
}

const RANGE_ATTRIBUTE: &str = "data-syntax-ranges";

pub(super) fn use_ranges(
    code_node: Signal<Option<MountedEvent>>,
    mut support: Signal<HighlightSupport>,
) {
    let active = use_hook(|| Rc::new(RefCell::new(None::<Subscription>)));
    let cleanup = Rc::clone(&active);
    use_drop(move || drop(cleanup.borrow_mut().take()));
    use_effect(move || {
        let code = code_node
            .read()
            .as_ref()
            .and_then(|event| event.data().downcast::<DomElement>().cloned());
        drop(active.borrow_mut().take());
        let subscription = code
            .filter(|code| code.is_connected())
            .and_then(Subscription::new);
        let mode = subscription
            .as_ref()
            .map_or(HighlightSupport::Unavailable, |entry| entry.support);
        *active.borrow_mut() = subscription;
        if *support.peek() != mode {
            support.set(mode);
        }
    });
}

struct Subscription {
    observer: MutationObserver,
    paint: Rc<RefCell<RangePaint>>,
    support: HighlightSupport,
    _callback: Closure<dyn Fn()>,
}

impl Subscription {
    fn new(code: DomElement) -> Option<Self> {
        let document = code.owner_document()?;
        let view = document.default_view()?;
        let css = Reflect::get(view.as_ref(), &"CSS".into()).ok()?;
        let registry = Reflect::get(&css, &"highlights".into()).ok()?;
        if registry.is_null_or_undefined() {
            return None;
        }
        let constructor = |name: &str| {
            Reflect::get(view.as_ref(), &name.into())
                .ok()?
                .dyn_into::<Function>()
                .ok()
        };
        let paint = Rc::new(RefCell::new(RangePaint {
            document: document.unchecked_into(),
            registry: registry.unchecked_into(),
            highlight_constructor: constructor("Highlight")?,
            sets: HashMap::new(),
        }));
        let callback_paint = Rc::clone(&paint);
        let callback_code = code.clone();
        let callback =
            Closure::own_aborting(move || callback_paint.borrow_mut().paint(&callback_code));
        let args = Array::of1(callback.as_js_value());
        let observer: MutationObserver =
            Reflect::construct(&constructor("MutationObserver")?, &args)
                .ok()?
                .unchecked_into();
        let subscription = Self {
            observer,
            paint,
            support: highlight_support(view.as_ref()),
            _callback: callback,
        };
        subscription
            .observer
            .observe(&code, &observer_options()?)
            .ok()?;
        subscription.paint.borrow_mut().paint(&code);
        Some(subscription)
    }
}

impl Drop for Subscription {
    fn drop(&mut self) {
        self.observer.disconnect();
        self.paint.borrow_mut().clear();
    }
}

fn observer_options() -> Option<Object> {
    let options = Object::new();
    for name in ["childList", "subtree", "characterData", "attributes"] {
        Reflect::set(&options, &name.into(), &JsValue::TRUE).ok()?;
    }
    let filter = Array::of1(&RANGE_ATTRIBUTE.into());
    Reflect::set(&options, &"attributeFilter".into(), filter.as_ref()).ok()?;
    Some(options)
}

fn highlight_support(view: &JsValue) -> HighlightSupport {
    let agent = Reflect::get(view, &"navigator".into())
        .and_then(|navigator| Reflect::get(&navigator, &"userAgent".into()))
        .ok()
        .and_then(|agent| agent.as_string())
        .unwrap_or_default();
    // Safari does not reliably composite selection and CSS highlight paint.
    if agent.contains("AppleWebKit") && !agent.contains("Chrome") {
        HighlightSupport::RangesOnly
    } else {
        HighlightSupport::Auto
    }
}

struct RangePaint {
    document: RangeDocument,
    registry: HighlightRegistry,
    highlight_constructor: Function,
    sets: HashMap<String, (Highlight, Vec<Range>)>,
}

impl RangePaint {
    fn paint(&mut self, code: &DomElement) {
        self.clear();
        let Ok(rows) = code.query_selector_all("[data-syntax-ranges]") else {
            return;
        };
        for row in (0..rows.length()).filter_map(|index| rows.item(index)) {
            let row: DomElement = row.unchecked_into();
            if let Some(spec) = row.get_attribute(RANGE_ATTRIBUTE)
                && let Some(node) = row
                    .first_child()
                    .filter(|node| node.node_type() == Node::TEXT_NODE)
            {
                let len = node.unchecked_ref::<Text>().length();
                for (kind, start, end) in spec.split_terminator(';').filter_map(parse_entry) {
                    if start <= end
                        && end <= len
                        && let Ok(range) = self.create_range(&node, start, end)
                    {
                        self.add_range(kind, range);
                    }
                }
            }
        }
    }

    fn create_range(&self, node: &Node, start: u32, end: u32) -> Result<Range, JsValue> {
        let range = self.document.create_range()?;
        range.set_start(node, start)?;
        range.set_end(node, end)?;
        Ok(range)
    }

    fn add_range(&mut self, kind: &str, range: Range) {
        let name = format!("astryx-code-{kind}");
        let (highlight, ranges) = match self.sets.entry(name) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                let highlight = self.registry.get(entry.key());
                let highlight = if highlight.is_null_or_undefined() {
                    let Ok(highlight) =
                        Reflect::construct(&self.highlight_constructor, &Array::new())
                    else {
                        return;
                    };
                    highlight
                } else {
                    highlight
                };
                let highlight = highlight.unchecked_into();
                self.registry.set(entry.key(), &highlight);
                entry.insert((highlight, Vec::new()))
            }
        };
        highlight.add(&range);
        ranges.push(range);
    }

    fn clear(&mut self) {
        for (name, (highlight, ranges)) in self.sets.drain() {
            for range in ranges {
                highlight.delete_range(&range);
            }
            // A sibling can use the same highlight, or other code can replace
            // that registry entry. Never remove either one's contribution.
            if highlight.size() == 0 && Object::is(highlight.as_ref(), &self.registry.get(&name)) {
                self.registry.delete_highlight(&name);
            }
        }
    }
}

fn parse_entry(entry: &str) -> Option<(&str, u32, u32)> {
    let (kind, offsets) = entry.split_once(':')?;
    let (start, end) = offsets.split_once(':')?;
    Some((kind, start.parse().ok()?, end.parse().ok()?))
}
