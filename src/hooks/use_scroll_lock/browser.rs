use std::cell::RefCell;
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use web_sys::Document;

use super::root_scroll_styles::{InlineStyles, RootScrollStyles};
use super::scrollbar_gutter::ScrollbarGutter;
use super::touch_guard::TouchGuard;

thread_local! {
    static DOCUMENT_HOLDS: RefCell<Vec<Weak<DocumentHold>>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn use_document_scroll_lock(is_locked: bool) {
    let hold = use_hook(|| Rc::new(RefCell::new(None)));
    let cleanup = Rc::clone(&hold);
    use_drop(move || drop(cleanup.borrow_mut().take()));
    use_effect(use_reactive((&is_locked,), move |(is_locked,)| {
        if is_locked {
            if hold.borrow().is_none() {
                *hold.borrow_mut() = DocumentHold::acquire();
            }
        } else {
            drop(hold.borrow_mut().take());
        }
    }));
}

struct DocumentHold {
    document: Document,
    // Field drop order matches the page unlock sequence.
    _touches: Option<TouchGuard>,
    _styles: RootScrollStyles,
    _gutter: Option<InlineStyles>,
}

impl DocumentHold {
    fn acquire() -> Option<Rc<Self>> {
        let document = web_sys::window()?.document()?;
        let existing = DOCUMENT_HOLDS.with_borrow_mut(|holds| {
            holds.retain(|hold| hold.strong_count() != 0);
            holds
                .iter()
                .filter_map(Weak::upgrade)
                .find(|hold| hold.document == document)
        });
        if existing.is_some() {
            return existing;
        }

        let root = document.document_element()?;
        let view = document.default_view()?;
        let prepared_gutter = ScrollbarGutter::prepare(&root, &view);
        let styles = RootScrollStyles::hold(&root, document.body().as_deref(), &view);
        let gutter = prepared_gutter.settle(&root);
        let touches = TouchGuard::install(&document, &view);
        let hold = Rc::new(Self {
            document,
            _touches: touches,
            _styles: styles,
            _gutter: gutter,
        });
        DOCUMENT_HOLDS.with_borrow_mut(|holds| holds.push(Rc::downgrade(&hold)));
        Some(hold)
    }
}
