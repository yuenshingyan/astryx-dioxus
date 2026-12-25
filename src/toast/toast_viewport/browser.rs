use std::cell::RefCell;
use std::collections::HashSet;
use std::iter::successors;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{
    Document, Element, EventTarget, FocusEvent as DomFocusEvent, FocusOptions, HtmlElement,
    KeyboardEvent as DomKeyEvent, Node, Window,
};

use crate::hooks::use_announce::{AnnouncePoliteness, Announcer};
use crate::hooks::use_clickable_container::INTERACTIVE_SELECTORS;
use crate::layer::ToastQueue;
use crate::toast::browser::{Listener, Observation, elements, field, matches, popover};

use super::row::{Row, RowEvent};

const ROW: &str = ".astryx-toast-viewport__row";
const ANNOUNCEMENT: &str = "[data-toast-announcement]";
const ANNOUNCEMENT_EXCLUSIONS: &str = "button,input,select,textarea,a[href],[role=\"button\"],[role=\"link\"],[tabindex],[contenteditable]:not([contenteditable=false]),svg,[role=\"img\"]";

pub(super) fn use_viewport(queue: ToastQueue) -> impl Fn(MountedEvent) {
    let notify = use_callback(move |event| {
        // Run queue callbacks in the Dioxus scope, after the DOM event has finished.
        spawn(async move {
            match event {
                RowEvent::Dismiss(id, reason) => queue.dismiss(id, reason),
                RowEvent::Exited(id) => queue.finish(id),
            }
        });
    });
    let controller = use_hook(|| Rc::new(RefCell::new(None::<Viewport>)));
    let cleanup = controller.clone();
    use_drop(move || drop(cleanup.take()));
    move |event| {
        let data = event.data();
        let Some(root) = data
            .downcast::<Element>()
            .and_then(|node| node.dyn_ref::<HtmlElement>())
        else {
            return;
        };
        drop(controller.take());
        controller.replace(Viewport::new(root, notify));
    }
}

struct Viewport {
    _mutations: Observation,
    _modals: Observation,
    _listeners: Vec<Listener>,
    _state: Rc<State>,
}

struct State {
    root: HtmlElement,
    doc: Document,
    view: Window,
    notify: EventHandler<RowEvent>,
    rows: RefCell<Vec<Rc<Row>>>,
    announced: RefCell<HashSet<u64>>,
    announcer: Announcer,
    focus: RefCell<FocusHistory>,
    last_modal: RefCell<Option<Element>>,
}

#[derive(Default)]
struct FocusHistory {
    return_target: Option<HtmlElement>,
    last_focused: Option<Element>,
    focused_row: Option<Element>,
}

impl Viewport {
    fn new(root: &HtmlElement, notify: EventHandler<RowEvent>) -> Option<Self> {
        let doc = root.owner_document()?;
        let view = doc.default_view()?;
        let document_root = doc.document_element()?;
        let last_modal = active_modal(&doc);
        let state = Rc::new(State {
            root: root.clone(),
            doc,
            view,
            notify,
            rows: RefCell::new(Vec::new()),
            announced: RefCell::new(HashSet::new()),
            announcer: Announcer::new(),
            focus: RefCell::default(),
            last_modal: RefCell::new(last_modal),
        });
        let weak = Rc::downgrade(&state);
        let mutations = Observation::new(
            &state.view,
            root,
            &[
                "data-toast-id",
                "data-exiting",
                "data-duration",
                "hidden",
                "popover",
            ],
            true,
            true,
            move |_| {
                if let Some(state) = weak.upgrade() {
                    state.sync();
                }
            },
        )
        .ok()?;
        let weak = Rc::downgrade(&state);
        let modals = Observation::new(
            &state.view,
            &document_root,
            &["open"],
            false,
            true,
            move |records| {
                if let Some(state) = weak
                    .upgrade()
                    .filter(|state| state.root.has_attribute("popover"))
                    && records.iter().any(|record| {
                        field(&record, "target")
                            .dyn_into::<Element>()
                            .ok()
                            .is_some_and(|target| matches(&target, "dialog"))
                    })
                {
                    state.modal_changed();
                }
            },
        )
        .ok()?;
        let weak = Rc::downgrade(&state);
        let focus_in = Listener::new(root, "focusin", None, move |event| {
            if let Some(state) = weak.upgrade()
                && let Some(event) = event.dyn_ref::<DomFocusEvent>()
            {
                state.record_focus(event);
            }
        })
        .ok()?;
        let weak = Rc::downgrade(&state);
        let focus_out = Listener::new(root, "focusout", None, move |event| {
            if let Some(state) = weak.upgrade()
                && let Some(event) = event.dyn_ref::<DomFocusEvent>()
            {
                state.record_blur(event);
            }
        })
        .ok()?;
        let weak = Rc::downgrade(&state);
        let keydown = Listener::new(&state.doc, "keydown", None, move |event| {
            if let Some(state) = weak.upgrade()
                && let Some(event) = event.dyn_ref::<DomKeyEvent>()
            {
                state.focus_shortcut(event);
            }
        })
        .ok()?;
        let weak = Rc::downgrade(&state);
        let modal_focus = Listener::new(&state.doc, "focusin", None, move |event| {
            if let Some(state) = weak
                .upgrade()
                .filter(|state| state.root.has_attribute("popover"))
                && event
                    .target()
                    .and_then(|target| target.dyn_into::<Element>().ok())
                    .is_some_and(|target| target.closest("dialog:modal").ok().flatten().is_some())
            {
                state.prepare_announcements();
                state.sync_rows();
            }
        })
        .ok()?;
        state.prepare_announcements();
        state.sync();
        Some(Self {
            _mutations: mutations,
            _modals: modals,
            _listeners: vec![focus_in, focus_out, keydown, modal_focus],
            _state: state,
        })
    }
}

impl State {
    fn dom_rows(&self) -> impl Iterator<Item = Element> + use<> {
        successors(
            self.root.first_element_child(),
            Element::next_element_sibling,
        )
        .filter(|row| matches(row, ROW))
    }

    fn sync(&self) {
        if !self.root.hidden() {
            popover(&self.root, true);
        }
        let current: Vec<_> = self.dom_rows().collect();
        let ordered: Vec<_> = self
            .rows
            .borrow()
            .iter()
            .map(|row| row.element().clone())
            .collect();
        self.recover_focus(&current, &ordered);
        let mut previous = self.rows.take();
        // Dispose detached rows before attaching replacements, then retain DOM order.
        previous.retain(|row| current.contains(row.element()));
        self.rows.replace(
            current
                .into_iter()
                .filter_map(|row| {
                    if let Some(index) = previous
                        .iter()
                        .position(|watcher| *watcher.element() == row)
                    {
                        Some(previous.remove(index))
                    } else {
                        Row::new(row, &self.root, &self.doc, &self.view, self.notify)
                            .ok()
                            .map(Rc::new)
                    }
                })
                .collect(),
        );
        self.sync_rows();
        if self.root.hidden() {
            popover(&self.root, false);
        }
    }

    fn sync_rows(&self) {
        // DOM operations in row synchronization can dispatch focus events synchronously.
        let rows = self.rows.borrow().clone();
        for row in rows {
            row.sync(|row, card, id| self.announce(row, card, id));
        }
    }

    fn modal_changed(&self) {
        let modal = active_modal(&self.doc);
        if *self.last_modal.borrow() == modal {
            return;
        }
        self.last_modal.replace(modal.clone());
        self.prepare_announcements();
        if modal.is_some() {
            popover(&self.root, false);
        }
        self.sync();
    }

    fn announcement_source(&self) -> Option<Element> {
        if self.root.has_attribute("popover") {
            let modals = open_modals(&self.doc);
            if !modals.is_empty() {
                return resolve_modal(&self.doc, &modals);
            }
        }
        Some(self.root.clone().into())
    }

    fn prepare_announcements(&self) {
        if let Some(source) = self.announcement_source() {
            self.announcer.prepare(&source, AnnouncePoliteness::Polite);
            self.announcer
                .prepare(&source, AnnouncePoliteness::Assertive);
        }
    }

    fn announce(&self, row: &Element, card: &HtmlElement, id: u64) {
        if self.announced.borrow().contains(&id) {
            return;
        }
        let Some(source) = self.announcement_source() else {
            return;
        };
        let has_custom_content = card.has_attribute("data-toast-announcement");
        let body = if has_custom_content {
            Some(card.clone().into())
        } else {
            card.query_selector(ANNOUNCEMENT).ok().flatten()
        };
        let Some(copy) = body
            .and_then(|body| body.clone_node_with_deep(true).ok())
            .and_then(|node| node.dyn_into::<Element>().ok())
        else {
            return;
        };
        if has_custom_content {
            for element in elements(&copy, ANNOUNCEMENT_EXCLUSIONS) {
                element.remove();
            }
        }
        let text = copy.text_content().unwrap_or_default();
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        let priority = if card.get_attribute("data-type").as_deref() == Some("error") {
            AnnouncePoliteness::Assertive
        } else {
            AnnouncePoliteness::Polite
        };
        let row = row.clone();
        let notification = id.to_string();
        self.announcer
            .announce(&source, text.to_owned(), priority, move || {
                row.is_connected()
                    && row.get_attribute("data-toast-id").as_deref() == Some(notification.as_str())
                    && !row.has_attribute("data-exiting")
            });
        self.announced.borrow_mut().insert(id);
    }

    fn record_focus(&self, event: &DomFocusEvent) {
        let related = event
            .related_target()
            .and_then(|target| target.dyn_into::<HtmlElement>().ok());
        let target = event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok());
        let mut focus = self.focus.borrow_mut();
        if let Some(related) = related
            && Some(&related) != self.doc.body().as_ref()
            && !self.root.contains(Some(&related))
        {
            focus.return_target = Some(related);
        }
        focus.focused_row = target
            .as_ref()
            .and_then(|target| target.closest(ROW).ok().flatten())
            .filter(|row| row.parent_element().as_ref() == Some(self.root.as_ref()));
        focus.last_focused = target;
    }

    fn record_blur(&self, event: &DomFocusEvent) {
        if let Some(related) = event.related_target()
            && self
                .doc
                .body()
                .is_none_or(|body| related != EventTarget::from(body))
            && !related
                .dyn_ref::<Node>()
                .is_some_and(|node| self.root.contains(Some(node)))
        {
            let mut focus = self.focus.borrow_mut();
            focus.last_focused = None;
            focus.focused_row = None;
        }
    }

    fn focus_shortcut(&self, event: &DomKeyEvent) {
        if event.key() != "F6"
            || event.default_prevented()
            || self.root.hidden()
            || self
                .doc
                .active_element()
                .is_some_and(|active| self.root.contains(Some(&active)))
        {
            return;
        }
        let Some(newest) = self.dom_rows().filter(is_shown).last() else {
            return;
        };
        let modals = open_modals(&self.doc);
        if !modals.is_empty()
            && !resolve_modal(&self.doc, &modals)
                .is_some_and(|modal| modal.contains(Some(&self.root)))
        {
            return;
        }
        if self.focus_control(&newest) || self.focus_element(&self.root) {
            event.prevent_default();
        }
    }

    fn recover_focus(&self, current: &[Element], ordered: &[Element]) {
        let root: &Element = self.root.as_ref();
        let is_body_focused = || {
            self.doc
                .body()
                .is_some_and(|body| self.doc.active_element() == Some(body.into()))
        };
        let (should_restore, lost_row, return_target) = {
            let mut focus = self.focus.borrow_mut();
            let should_restore = focus.last_focused.as_ref() == Some(root) && self.root.hidden();
            let lost_row = focus
                .focused_row
                .as_ref()
                .filter(|row| {
                    !current.contains(row)
                        || (!row.has_attribute("data-exiting")
                            && !focus
                                .last_focused
                                .as_ref()
                                .is_some_and(|last| row.contains(Some(last))))
                })
                .cloned();
            if should_restore || lost_row.is_some() {
                focus.last_focused = None;
                focus.focused_row = None;
            }
            (should_restore, lost_row, focus.return_target.clone())
        };
        if should_restore
            && (is_body_focused() || self.doc.active_element().as_ref() == Some(root))
            && let Some(target) = &return_target
        {
            self.focus_element(target);
        }
        let Some(row) = lost_row.filter(|_| is_body_focused()) else {
            return;
        };
        let mut candidates = vec![row.clone()];
        if let Some(index) = ordered.iter().position(|candidate| *candidate == row) {
            candidates.extend_from_slice(&ordered[index + 1..]);
            candidates.extend(ordered[..index].iter().rev().cloned());
        } else {
            candidates.extend_from_slice(ordered);
        }
        candidates.extend(current.iter().rev().filter(|row| is_shown(row)).cloned());
        let mut tried = Vec::new();
        let did_focus = candidates.into_iter().any(|candidate| {
            if tried.contains(&candidate) || !current.contains(&candidate) || !is_shown(&candidate)
            {
                return false;
            }
            let focused = self.focus_control(&candidate);
            tried.push(candidate);
            focused
        });
        if !did_focus
            && !return_target
                .as_ref()
                .is_some_and(|target| self.focus_element(target))
        {
            self.focus_element(&self.root);
        }
    }

    fn focus_control(&self, row: &Element) -> bool {
        elements(row, INTERACTIVE_SELECTORS).any(|control| {
            !matches(
                &control,
                ":disabled,[aria-disabled=\"true\"],[tabindex=\"-1\"]",
            ) && control
                .closest("[hidden],[inert],[aria-hidden=\"true\"]")
                .ok()
                .flatten()
                .is_none()
                && control
                    .dyn_ref::<HtmlElement>()
                    .is_some_and(|control| self.focus_element(control))
        })
    }

    fn focus_element(&self, element: &HtmlElement) -> bool {
        if !element.is_connected() || self.doc.body().as_ref() == Some(element) {
            return false;
        }
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        element.focus_with_options(&options).is_ok()
            && self.doc.active_element().as_ref() == Some(element.as_ref())
    }
}

fn is_shown(row: &Element) -> bool {
    !row.has_attribute("data-exiting")
}

fn open_modals(doc: &Document) -> Vec<Element> {
    doc.document_element()
        .into_iter()
        .flat_map(|root| elements(&root, "dialog[open]"))
        .filter(|dialog| matches(dialog, ":modal"))
        .collect()
}

fn active_modal(doc: &Document) -> Option<Element> {
    resolve_modal(doc, &open_modals(doc))
}

fn resolve_modal(doc: &Document, modals: &[Element]) -> Option<Element> {
    // Do not guess native modal order from document order.
    doc.active_element()
        .and_then(|active| active.closest("dialog:modal").ok().flatten())
        .or_else(|| match modals {
            [only] => Some(only.clone()),
            _ => None,
        })
}
