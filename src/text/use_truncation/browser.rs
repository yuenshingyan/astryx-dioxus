use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::Reflect;
use web_sys::{Document, Element, Event, Node};

use crate::utils::shared_mutation_observer::{
    ContentCallback, ContentObservation, observe_content,
};
use crate::utils::shared_resize_observer::{ResizeSubscription, observe_resize};

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Document)]
    type RangeDocument;
    #[wasm_bindgen(method, structural, catch, js_name = createRange)]
    fn create_range(this: &RangeDocument) -> Result<ContentRange, JsValue>;
    type ContentRange;
    #[wasm_bindgen(method, structural, catch, js_name = selectNodeContents)]
    fn select_contents(this: &ContentRange, node: &Node) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = getBoundingClientRect)]
    fn bounds(this: &ContentRange) -> Result<JsValue, JsValue>;
}

const CHANGE_EVENT: &str = "astryxtruncationchange";

#[derive(Clone, Default, PartialEq)]
pub(crate) struct Answer {
    pub(crate) is_truncated: bool,
    pub(crate) full_text: String,
    is_plain: bool,
}

thread_local! {
    static ANSWERS: RefCell<Vec<(Element, Answer)>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn answer(element: &Element) -> Option<Answer> {
    ANSWERS.with(|answers| {
        answers
            .borrow()
            .iter()
            .find(|(root, _)| root == element)
            .map(|(_, value)| value.clone())
    })
}

fn forget(element: &Element) {
    let _ = ANSWERS.try_with(|answers| answers.borrow_mut().retain(|(root, _)| root != element));
}

pub(super) struct Measurement {
    state: Rc<RefCell<State>>,
}

struct State {
    element: Option<Element>,
    kept_for: Option<Element>,
    max_lines: u32,
    is_expanded: bool,
    answer: Answer,
    resize: Option<ResizeSubscription>,
    content: Option<ContentObservation>,
    removal: Option<ContentObservation>,
    is_truncated: Signal<bool>,
    full_text: Signal<String>,
    is_plain_overflow: Signal<bool>,
}

impl Measurement {
    pub(super) fn new(
        is_truncated: Signal<bool>,
        full_text: Signal<String>,
        is_plain_overflow: Signal<bool>,
    ) -> Self {
        Self {
            state: Rc::new(RefCell::new(State {
                element: None,
                kept_for: None,
                max_lines: 0,
                is_expanded: false,
                answer: Answer::default(),
                resize: None,
                content: None,
                removal: None,
                is_truncated,
                full_text,
                is_plain_overflow,
            })),
        }
    }

    pub(super) fn attach(&self, id: &str, max_lines: u32, is_expanded: bool) {
        let state = self.state.borrow();
        if max_lines == 0
            && state.max_lines == 0
            && state.element.is_none()
            && state.kept_for.is_none()
            && state.answer == Answer::default()
        {
            return;
        }
        drop(state);
        let element = web_sys::window()
            .and_then(|view| view.document())
            .and_then(|document| {
                let nodes = document
                    .query_selector_all("[data-astryx-truncation-id]")
                    .ok()?;
                (0..nodes.length())
                    .filter_map(|index| nodes.item(index)?.dyn_into::<Element>().ok())
                    .find(|node| {
                        node.get_attribute("data-astryx-truncation-id").as_deref() == Some(id)
                    })
            });
        attach(&self.state, element, max_lines, is_expanded);
    }
}

impl Drop for Measurement {
    fn drop(&mut self) {
        if let Some(element) = self.state.borrow().element.as_ref() {
            forget(element);
        }
    }
}

fn attach(state: &Rc<RefCell<State>>, element: Option<Element>, max_lines: u32, is_expanded: bool) {
    {
        let mut state = state.borrow_mut();
        if state.element == element
            && state.max_lines == max_lines
            && state.is_expanded == is_expanded
        {
            return;
        }
        state.resize = None;
        state.content = None;
        state.removal = None;
        let previous = state.element.take();
        if is_expanded && !state.is_expanded {
            state.kept_for = previous.clone();
        }
        if previous != element {
            if let Some(previous) = &previous {
                forget(previous);
            }
            if !is_expanded {
                state.answer = Answer::default();
            }
        }
        if is_expanded && element.is_none() {
            state.kept_for = previous.or(state.kept_for.take());
        } else if !is_expanded
            && (state
                .kept_for
                .take()
                .is_some_and(|root| Some(root) != element)
                || element.is_none()
                || max_lines == 0)
        {
            state.answer = Answer::default();
        }
        state.element = element.clone();
        state.max_lines = max_lines;
        state.is_expanded = is_expanded;
    }
    if !is_expanded || element.is_some() {
        publish(state);
    }
    let Some(element) = element else { return };
    if max_lines > 0 && !is_expanded {
        let active = Rc::downgrade(state);
        let resize = observe_resize(
            &element,
            Rc::new(move |_| {
                if let Some(state) = active.upgrade() {
                    check(&state);
                }
            }),
            true,
        );
        let has_resize = element
            .owner_document()
            .and_then(|doc| doc.default_view())
            .is_some_and(|view| {
                Reflect::get(view.as_ref(), &"ResizeObserver".into())
                    .is_ok_and(|value| value.is_function())
            });
        if !has_resize {
            check(state);
        }
        let active = Rc::downgrade(state);
        let content = observe_content(
            &element,
            ContentCallback::new(move || {
                if let Some(state) = active.upgrade() {
                    check(&state);
                }
            }),
        );
        let mut state = state.borrow_mut();
        state.resize = resize;
        state.content = content;
    }
    if (max_lines > 0 || is_expanded)
        && let Some(document) = element.owner_document()
    {
        let active = Rc::downgrade(state);
        state.borrow_mut().removal = observe_content(
            &document,
            ContentCallback::new(move || {
                if !element.is_connected()
                    && let Some(state) = active.upgrade()
                {
                    attach(&state, None, max_lines, is_expanded);
                }
            }),
        );
    }
}

fn check(state: &Rc<RefCell<State>>) {
    {
        let mut state = state.borrow_mut();
        let Some(root) = state.element.as_ref().filter(|root| root.is_connected()) else {
            return;
        };
        if state.is_expanded || state.max_lines == 0 {
            return;
        }
        let offset = |name| {
            Reflect::get(root.as_ref(), &JsValue::from_str(name))
                .ok()
                .and_then(|value| value.as_f64())
                .unwrap_or_default()
        };
        let is_truncated = if state.max_lines == 1 {
            f64::from(root.scroll_width()) > offset("offsetWidth")
        } else {
            let height = range_height(root).unwrap_or_else(|| f64::from(root.scroll_height()));
            height > offset("offsetHeight")
        };
        let is_plain = is_truncated && root.first_element_child().is_none()
            && root.closest("a[href],button,input,select,textarea,label,summary,[contenteditable],[inert],[aria-hidden=\"true\"],[role]").ok().flatten().is_none()
            && root.parent_element().and_then(|parent| parent.closest("[tabindex]").ok().flatten()).is_none();
        let answer = Answer {
            is_truncated,
            full_text: root.text_content().unwrap_or_default(),
            is_plain,
        };
        if state.answer == answer {
            return;
        }
        state.answer = answer;
    }
    publish(state);
}

fn range_height(root: &Element) -> Option<f64> {
    let range = root
        .owner_document()?
        .unchecked_ref::<RangeDocument>()
        .create_range()
        .ok()?;
    range.select_contents(root).ok()?;
    Reflect::get(&range.bounds().ok()?, &"height".into())
        .ok()?
        .as_f64()
}

fn publish(state: &RefCell<State>) {
    let (element, answer, mut truncated, mut text, mut plain) = {
        let state = state.borrow();
        (
            state.element.clone(),
            state.answer.clone(),
            state.is_truncated,
            state.full_text,
            state.is_plain_overflow,
        )
    };
    if let Some(element) = element {
        ANSWERS.with(|answers| {
            let mut answers = answers.borrow_mut();
            if let Some((_, value)) = answers.iter_mut().find(|(root, _)| root == &element) {
                *value = answer.clone();
            } else {
                answers.push((element.clone(), answer.clone()));
            }
        });
        if let Ok(event) = Event::new(CHANGE_EVENT) {
            let _ = element.dispatch_event(&event);
        }
    }
    if *truncated.peek() != answer.is_truncated {
        truncated.set(answer.is_truncated);
    }
    if *plain.peek() != answer.is_plain {
        plain.set(answer.is_plain);
    }
    if *text.peek() != answer.full_text {
        text.set(answer.full_text);
    }
}
