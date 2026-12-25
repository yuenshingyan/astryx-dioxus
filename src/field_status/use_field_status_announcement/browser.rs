use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element as DomElement, window};

use crate::hooks::use_announce::{AnnouncePoliteness, Announcer};

fn root_for(marker: &str) -> Option<DomElement> {
    let document = window()?.document()?;
    let candidates = document
        .query_selector_all("[data-astryx-field-status]")
        .ok()?;
    (0..candidates.length()).find_map(|index| {
        let node = candidates.item(index)?;
        // querySelectorAll returns only elements, including adopted-frame nodes.
        let element = node.unchecked_into::<DomElement>();
        (element.get_attribute("data-astryx-field-status").as_deref() == Some(marker))
            .then(|| element.clone())
    })
}

fn is_eligible(root: &DomElement) -> bool {
    if !root.is_connected() {
        return false;
    }
    let mut parent = root.parent_element();
    while let Some(element) = parent {
        match element.get_attribute("aria-live").as_deref() {
            Some("polite" | "assertive") => return false,
            Some("off") => return true,
            _ => {}
        }
        if matches!(
            element.get_attribute("role").as_deref(),
            Some("log" | "status" | "alert")
        ) {
            return false;
        }
        parent = element.parent_element();
    }
    true
}

pub(super) fn use_status_announcement(id: String, message: String, is_error: bool) {
    let writer = use_hook(|| Rc::new(RefCell::new(Some(Announcer::new()))));
    let cleanup = writer.clone();
    use_drop(move || {
        let previous = cleanup.borrow_mut().take();
        drop(previous);
    });
    use_effect(use_reactive!(|(id, message, is_error)| {
        let current = writer.borrow();
        let Some(announcer) = current.as_ref() else {
            return;
        };
        announcer.withdraw_pending();
        let Some(root) = root_for(&id) else { return };
        if message.is_empty() {
            return;
        }
        let politeness = if is_error {
            AnnouncePoliteness::Assertive
        } else {
            AnnouncePoliteness::Polite
        };
        let eligibility_root = root.clone();
        announcer.announce(&root, message, politeness, move || {
            is_eligible(&eligibility_root)
        });
    }));
}
