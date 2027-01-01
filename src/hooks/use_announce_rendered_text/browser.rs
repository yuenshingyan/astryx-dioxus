use std::cell::{Cell, RefCell};
use std::iter::successors;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Object, Reflect};
use web_sys::{Document, Element, Node, Window, window};

use crate::hooks::use_announce::{AnnouncePoliteness, Announcer, unique_match};

use super::utterance::Utterance;

const HIDDEN: &str = "[aria-hidden=\"true\"],[hidden]";
const INELIGIBLE: &str = "[aria-hidden=\"true\"],[hidden],[inert]";
const LIVE_CONTAINER: &str = concat!(
    "[role=\"log\"],[role=\"status\"],[role=\"alert\"],",
    "[aria-live=\"polite\"],[aria-live=\"assertive\"]"
);
const BLOCKS: &str = "p,div,li,br,h1,h2,h3,h4,h5,h6";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element, js_name = Element)]
    type VisibilityElement;

    #[wasm_bindgen(method, structural, catch, js_name = checkVisibility)]
    fn check_visibility(this: &VisibilityElement, options: &Object) -> Result<bool, JsValue>;

    #[wasm_bindgen(extends = Window, js_name = Window)]
    type StyleWindow;

    #[wasm_bindgen(method, structural, catch, js_name = getComputedStyle)]
    fn computed_style(this: &StyleWindow, element: &Element) -> Result<ComputedStyle, JsValue>;

    #[wasm_bindgen(js_name = CSSStyleDeclaration)]
    type ComputedStyle;

    #[wasm_bindgen(method, structural, js_name = getPropertyValue)]
    fn property(this: &ComputedStyle, name: &str) -> String;
}

#[derive(Clone)]
struct Config {
    selector: String,
    is_active: bool,
    fallback: String,
    occasion: String,
    revision: u64,
}

pub(super) fn use_browser_reader(
    selector: String,
    is_active: bool,
    fallback: String,
    occasion: String,
) -> EventHandler<MountedEvent> {
    let state = use_hook(|| Rc::new(RefCell::new(None::<Reader>)));
    let revision = use_hook(|| Rc::new(Cell::new(0_u64)));
    revision.set(revision.get().wrapping_add(1));
    let config = Config {
        selector,
        is_active,
        fallback,
        occasion,
        revision: revision.get(),
    };
    let cleanup = state.clone();
    use_drop(move || {
        cleanup.borrow_mut().take();
    });
    let effect_config = config.clone();
    let effect_state = state.clone();
    let mut effect = use_effect(move || update(&effect_state, &effect_config));
    // Even with equal props, an owner render can change rich child text.
    // Both the effect and mount read after commit; one revision reads a root once.
    effect.mark_dirty();
    EventHandler::new(move |_| {
        if let Some(document) = window().and_then(|window| window.document()) {
            state
                .borrow_mut()
                .get_or_insert_with(|| Reader::new(document));
            update(&state, &config);
        }
    })
}

struct Reader {
    document: Document,
    announcer: Announcer,
    current: Option<(Element, u64)>,
    utterance: Utterance,
    is_active: bool,
    is_first: bool,
    was_loading_on_mount: bool,
}

impl Reader {
    fn new(document: Document) -> Self {
        let was_loading_on_mount = document.ready_state() != "complete";
        Self {
            document,
            announcer: Announcer::new(),
            current: None,
            utterance: Utterance::default(),
            is_active: false,
            is_first: true,
            was_loading_on_mount,
        }
    }

    fn read(&mut self, config: &Config) -> Option<(Element, String)> {
        self.is_active = config.is_active;
        let Some(root) = unique_match(&self.document, &config.selector) else {
            self.current = None;
            self.rearm();
            return None;
        };
        if self
            .current
            .as_ref()
            .is_some_and(|(last_root, revision)| *revision == config.revision && last_root == &root)
        {
            return None;
        }
        self.current = Some((root.clone(), config.revision));
        let is_first = std::mem::take(&mut self.is_first);
        if !self.is_active || !is_eligible(&root) {
            self.rearm();
            return None;
        }
        let text = display_text(&root, &self.document, &config.fallback);
        if !self.utterance.remember(&config.occasion, &text) {
            return None;
        }
        // Dioxus retains this SSR attribute on listening/mounted roots even
        // when hydration occurs after the browser finished loading the page.
        if (is_first && (self.was_loading_on_mount || root.has_attribute("data-node-hydration")))
            || self.document.ready_state() != "complete"
        {
            return None;
        }
        Some((root, text))
    }

    fn rearm(&mut self) {
        self.announcer.withdraw_pending();
        self.utterance.rearm();
    }
}

fn update(state: &Rc<RefCell<Option<Reader>>>, config: &Config) {
    let next = state
        .borrow_mut()
        .as_mut()
        .and_then(|reader| reader.read(config));
    let Some((root, text)) = next else {
        return;
    };
    let reader = state.borrow();
    let Some(reader) = reader.as_ref() else {
        return;
    };
    // Neither an obsolete DOM root nor an unmounted reader can deliver words.
    let current_root = root.clone();
    let state = Rc::downgrade(state);
    reader
        .announcer
        .announce(&root, text, AnnouncePoliteness::Polite, move || {
            state.upgrade().is_some_and(|state| {
                state.borrow().as_ref().is_some_and(|reader| {
                    reader.is_active
                        && reader
                            .current
                            .as_ref()
                            .is_some_and(|(root, _)| root == &current_root && is_eligible(root))
                })
            })
        });
}

fn is_eligible(root: &Element) -> bool {
    root.is_connected()
        && !is_within(root, INELIGIBLE)
        && !root
            .parent_element()
            .is_some_and(|parent| is_within(&parent, LIVE_CONTAINER))
        && is_visible(root)
}

fn is_visible(element: &Element) -> bool {
    let options = Object::new();
    let _ = Reflect::set(
        &options,
        &JsValue::from_str("visibilityProperty"),
        &JsValue::TRUE,
    );
    let element: &VisibilityElement = element.unchecked_ref();
    // Older engines without checkVisibility still get the attribute checks.
    element.check_visibility(&options).unwrap_or(true)
}

fn is_within(element: &Element, selector: &str) -> bool {
    element.closest(selector).ok().flatten().is_some()
}

fn display_text(root: &Element, document: &Document, fallback: &str) -> String {
    let view = document.default_view();
    let view = view
        .as_ref()
        .map(|window| window.unchecked_ref::<StyleWindow>());
    let text = children(root)
        .filter_map(|child| match child.node_type() {
            Node::TEXT_NODE => child.text_content().map(|text| normalize(&text)),
            Node::ELEMENT_NODE => child.dyn_into::<Element>().ok().and_then(|element| {
                (!element.matches(HIDDEN).unwrap_or(false)).then(|| rendered_text(view, &element))
            }),
            _ => None,
        })
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if !text.is_empty() {
        return text;
    }
    let labels = root.get_attribute("aria-labelledby").unwrap_or_default();
    let name = labels
        .split(is_space)
        .filter_map(|id| document.get_element_by_id(id))
        .filter(|element| !is_within(element, HIDDEN))
        .map(|element| rendered_text(view, &element))
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if name.is_empty() {
        normalize(fallback)
    } else {
        name
    }
}

fn children(root: &Element) -> impl Iterator<Item = Node> {
    successors(root.first_child(), Node::next_sibling)
}

fn rendered_text(view: Option<&StyleWindow>, element: &Element) -> String {
    let mut text = String::new();
    let parent_display = display_of(view, element);
    for child in children(element) {
        read_node(view, child, &parent_display, &mut text);
    }
    normalize(&text)
}

fn read_node(view: Option<&StyleWindow>, node: Node, parent_display: &str, text: &mut String) {
    if node.node_type() == Node::TEXT_NODE {
        if let Some(part) = node.text_content() {
            text.push_str(&part);
        }
        return;
    }
    let Ok(element) = node.dyn_into::<Element>() else {
        return;
    };
    if element.matches(HIDDEN).unwrap_or(false) {
        return;
    }
    let display = display_of(view, &element);
    let is_block = element.matches(BLOCKS).unwrap_or(false)
        || (!display.is_empty() && display != "contents" && !display.starts_with("inline"))
        || parent_display
            .split(|ch: char| !ch.is_ascii_alphanumeric() && ch != '_')
            .any(|word| matches!(word, "flex" | "grid"));
    if is_block {
        text.push(' ');
    }
    for child in children(&element) {
        read_node(view, child, &display, text);
    }
    if is_block {
        text.push(' ');
    }
}

fn display_of(view: Option<&StyleWindow>, element: &Element) -> String {
    view.and_then(|view| view.computed_style(element).ok())
        .map_or_else(String::new, |style| style.property("display"))
}

fn is_space(ch: char) -> bool {
    // Keep the same whitespace definition as the browser reader's normalization.
    (ch.is_whitespace() && ch != '\u{85}') || ch == '\u{feff}'
}

fn normalize(text: &str) -> String {
    text.split(is_space)
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}
