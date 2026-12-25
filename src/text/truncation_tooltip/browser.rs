use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use wasm_bindgen::JsCast;
use web_sys::js_sys::{Reflect, WeakSet};
use web_sys::{
    Document, Element, Event, FocusEvent, HtmlElement, KeyboardEvent, Node, PointerEvent,
};

use crate::layer::gesture_counter::TruncationTapRecognizer;
use crate::text::use_truncation::answer;
use crate::tooltip::feedback::{FeedbackTooltip, is_keyboard_navigation};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

thread_local! {
    static PAGES: RefCell<Vec<Weak<Page>>> = const { RefCell::new(Vec::new()) };
    static WANTED: WeakSet<Element> = WeakSet::new_typed();
}

pub(super) struct Interest {
    id: String,
    record: Rc<Record>,
    page: Rc<Page>,
    _measurement: InputSubscription,
}

struct Record {
    root: Element,
    tooltip: FeedbackTooltip,
    is_wanted: Cell<bool>,
}

struct Page {
    document: Document,
    records: RefCell<Vec<Weak<Record>>>,
    tap: RefCell<TruncationTapRecognizer<u64>>,
    is_touch: Cell<bool>,
    listeners: RefCell<Vec<InputSubscription>>,
}

fn node(target: Option<web_sys::EventTarget>) -> Option<Node> {
    target?.dyn_into().ok()
}

impl Interest {
    pub(super) fn sync(owner: &mut Option<Self>, id: String, is_enabled: bool) {
        let next = is_enabled
            .then(|| {
                let document = web_sys::window()?.document()?;
                let nodes = document
                    .query_selector_all("[data-astryx-truncation-id]")
                    .ok()?;
                let root = (0..nodes.length())
                    .filter_map(|index| nodes.item(index)?.dyn_into::<Element>().ok())
                    .find(|element| {
                        element
                            .get_attribute("data-astryx-truncation-id")
                            .as_deref()
                            == Some(id.as_str())
                    })?;
                Some((document, root))
            })
            .flatten();
        if owner.as_ref().is_some_and(|existing| {
            existing.id == id
                && next
                    .as_ref()
                    .is_some_and(|(_, root)| root == &existing.record.root)
        }) {
            return;
        }
        drop(owner.take());
        if let Some((document, root)) = next {
            *owner = Self::attach(id, document, root);
        }
    }

    fn attach(id: String, document: Document, root: Element) -> Option<Self> {
        let page = Page::for_document(document)?;
        let tooltip = FeedbackTooltip::attach_truncation(&root, id.clone())?;
        let record = Rc::new(Record {
            is_wanted: Cell::new(WANTED.with(|wanted| wanted.has(&root))),
            root,
            tooltip,
        });
        page.records.borrow_mut().push(Rc::downgrade(&record));
        let weak = Rc::downgrade(&record);
        let measurement = listen_input(
            &record.root,
            "astryxtruncationchange",
            move |_| {
                if let Some(record) = weak.upgrade() {
                    record.refresh();
                }
                Ok(())
            },
            Default::default(),
        )
        .ok()?;
        record.refresh();
        Some(Self {
            id,
            record,
            page,
            _measurement: measurement,
        })
    }
}

impl Drop for Interest {
    fn drop(&mut self) {
        self.page.tap.borrow_mut().dispose(&self.record.identity());
        self.page
            .records
            .borrow_mut()
            .retain(|record| !record.ptr_eq(&Rc::downgrade(&self.record)));
        if !self.record.root.is_connected() {
            let _ = WANTED.try_with(|wanted| wanted.delete(&self.record.root));
        }
    }
}

impl Record {
    fn identity(&self) -> u64 {
        self as *const Self as usize as u64
    }

    fn text(&self) -> Option<String> {
        answer(&self.root)
            .filter(|answer| answer.is_truncated)
            .map(|answer| answer.full_text)
    }

    fn want(&self) -> Option<String> {
        let text = self.text()?;
        self.is_wanted.set(true);
        WANTED.with(|wanted| wanted.add(&self.root));
        self.tooltip.mount_truncation(&text).then_some(text)
    }

    fn refresh(&self) {
        match self.text() {
            Some(text) if self.is_wanted.get() => {
                self.tooltip.mount_truncation(&text);
            }
            None => self.tooltip.remove_truncation(),
            Some(_) => {}
        }
    }
}

impl Page {
    fn for_document(document: Document) -> Option<Rc<Self>> {
        PAGES.with(|pages| {
            let mut pages = pages.borrow_mut();
            pages.retain(|page| page.strong_count() > 0);
            if let Some(page) = pages
                .iter()
                .filter_map(Weak::upgrade)
                .find(|page| page.document == document)
            {
                return Some(page);
            }
            let page = Rc::new(Self {
                document,
                records: RefCell::default(),
                tap: RefCell::default(),
                is_touch: Cell::new(false),
                listeners: RefCell::default(),
            });
            page.listen()?;
            pages.push(Rc::downgrade(&page));
            Some(page)
        })
    }

    fn listen(self: &Rc<Self>) -> Option<()> {
        for kind in [
            "pointerover",
            "pointerout",
            "focusin",
            "focusout",
            "pointerdown",
            "pointermove",
            "pointerup",
            "pointercancel",
            "click",
            "keydown",
            "scroll",
        ] {
            let page = Rc::downgrade(self);
            let listener = listen_input(
                &self.document,
                kind,
                move |event| {
                    if let Some(page) = page.upgrade() {
                        page.input(kind, &event);
                    }
                    Ok(())
                },
                InputListenerOptions {
                    is_capture: true,
                    is_passive: matches!(kind, "pointerdown" | "pointermove" | "scroll"),
                    ..Default::default()
                },
            )
            .ok()?;
            self.listeners.borrow_mut().push(listener);
        }
        Some(())
    }

    fn input(&self, kind: &str, event: &Event) {
        let node = node(event.target());
        let candidates: Vec<_> = self
            .records
            .borrow()
            .iter()
            .filter_map(Weak::upgrade)
            .filter(|record| record.root.contains(node.as_ref()))
            .collect();
        if let Some(pointer) = event.dyn_ref::<PointerEvent>() {
            let coordinate = |key: &str| {
                Reflect::get(pointer.as_ref(), &key.into())
                    .ok()
                    .and_then(|value| value.as_f64())
                    .unwrap_or_default()
            };
            let point = (coordinate("clientX"), coordinate("clientY"));
            let related = self::node(pointer.related_target());
            match kind {
                "pointerover" if pointer.pointer_type() != "touch" => {
                    for record in &candidates {
                        if !record.root.contains(related.as_ref()) && record.want().is_some() {
                            let weak = Rc::downgrade(record);
                            record
                                .tooltip
                                .hover_truncation(move || weak.upgrade()?.text());
                        }
                    }
                }
                "pointerout" => {
                    for record in &candidates {
                        if !record.root.contains(related.as_ref()) {
                            record.tooltip.leave_truncation(related.as_ref());
                        }
                    }
                }
                "pointerdown" => {
                    let is_touch = matches!(pointer.pointer_type().as_str(), "touch" | "pen");
                    self.is_touch.set(is_touch);
                    self.tap.borrow_mut().forget();
                    for record in &candidates {
                        record.tooltip.press_truncation(is_touch);
                        if is_touch {
                            self.tap.borrow_mut().press(
                                record.identity(),
                                pointer.pointer_id(),
                                point,
                                pointer.is_primary(),
                                pointer.button(),
                            );
                        }
                    }
                }
                "pointermove" => self
                    .tap
                    .borrow_mut()
                    .move_pointer(pointer.pointer_id(), point),
                "pointerup" => self.tap.borrow_mut().release(pointer.pointer_id(), |id| {
                    candidates.iter().any(|record| record.identity() == *id)
                }),
                "pointercancel" => self.tap.borrow_mut().cancel(pointer.pointer_id()),
                _ => {}
            }
        }
        match kind {
            "focusin"
                if !self.is_touch.get()
                    && node
                        .as_ref()
                        .and_then(|node| node.dyn_ref::<Element>())
                        .is_some_and(|node| node.matches(":focus-visible").unwrap_or(false)) =>
            {
                for record in candidates {
                    if let Some(text) = record.want() {
                        record
                            .tooltip
                            .focus_truncation(event.target().as_ref(), &text);
                    }
                }
            }
            "focusout" if event.dyn_ref::<FocusEvent>().is_some() => {
                for record in candidates {
                    record.tooltip.blur_truncation(event.target().as_ref());
                }
            }
            "keydown" => {
                self.tap.borrow_mut().forget();
                if event
                    .dyn_ref::<KeyboardEvent>()
                    .is_some_and(|event| is_keyboard_navigation(event, node.as_ref()))
                {
                    self.is_touch.set(false);
                }
            }
            "scroll" => self.tap.borrow_mut().forget(),
            "click" => {
                let id = self.tap.borrow_mut().click(|id| {
                    candidates
                        .iter()
                        .any(|record| record.identity() == *id && record.root.is_connected())
                });
                if let Some(record) =
                    id.and_then(|id| candidates.iter().find(|record| record.identity() == id))
                    && let Some(target) = node.as_ref().and_then(|node| node.dyn_ref::<Element>())
                    && let Some(text) = record.want()
                {
                    record.tooltip.tap_truncation(target, &text);
                }
            }
            _ => {}
        }
    }
}

/// Cut-label adapter used only on keyboard focus. Do not measure labels at rest.
pub(crate) fn cut_text_on_keyboard_focus(root: &Element) -> Option<String> {
    let view = root.owner_document()?.default_view()?;
    let is_excluded = |node: &Element| {
        node.closest("[hidden],[aria-hidden=\"true\"],input,textarea,select,[contenteditable]:not([contenteditable=\"false\"]),[role=\"combobox\"],[role=\"listbox\"],[role=\"searchbox\"],[role=\"spinbutton\"],[role=\"slider\"],[role=\"textbox\"]").ok().flatten().is_some()
            || view.get_computed_style(node).ok().flatten().is_some_and(|style| {
                let property = |name| style.get_property_value(name).unwrap_or_default();
                let clip = property("clip");
                let path = property("clip-path");
                property("position") == "absolute" && ((!clip.is_empty() && clip != "auto") || (!path.is_empty() && path != "none"))
            })
    };
    let overflows = |node: &Element| {
        let width = if node.client_width() != 0 {
            node.client_width()
        } else {
            node.dyn_ref::<HtmlElement>()
                .map_or(0, HtmlElement::offset_width)
        };
        width > 0 && node.scroll_width() > width
    };
    let children = root.query_selector_all("*").ok()?;
    if !overflows(root)
        && !(0..children.length())
            .filter_map(|index| children.item(index)?.dyn_into::<Element>().ok())
            .any(|node| !is_excluded(&node) && overflows(&node))
    {
        return None;
    }
    let mut text = String::new();
    collect_text(root, &is_excluded, &mut text);
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    (!text.is_empty()).then_some(text)
}

fn collect_text(node: &Node, is_excluded: &impl Fn(&Element) -> bool, text: &mut String) {
    if node.node_type() == Node::TEXT_NODE {
        if let Some(value) = node.text_content() {
            text.push_str(&value);
        }
    } else if let Some(element) = node.dyn_ref::<Element>()
        && !is_excluded(element)
    {
        let children = node.child_nodes();
        for child in (0..children.length()).filter_map(|index| children.item(index)) {
            collect_text(&child, is_excluded, text);
        }
    }
}
