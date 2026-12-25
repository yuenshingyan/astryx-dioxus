// Adapted from Astryx utils/touchHitArea. See THIRD_PARTY_NOTICES.md.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Document, HtmlElement, Window};

use crate::utils::hit_area::HitAreaWatch;
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

thread_local! {
    static HELD: RefCell<Vec<Weak<Entry>>> = const { RefCell::new(Vec::new()) };
}

/// One hold on the element's coarse-pointer CSS band and capture click check.
pub(crate) struct TouchHitArea(Rc<Entry>);

struct Entry {
    element: HtmlElement,
    document: Document,
    view: Window,
    holders: Cell<usize>,
    _click: InputSubscription,
    _watch: Rc<HitAreaWatch>,
    styles: Rc<Styles>,
}

struct Styles {
    element: HtmlElement,
    saved: RefCell<Vec<Property>>,
}

struct Property {
    name: String,
    original: String,
    priority: String,
    written: String,
}

impl TouchHitArea {
    pub(crate) fn hold(element: &HtmlElement) -> Option<Self> {
        let document = element.owner_document()?;
        HELD.with(|held| {
            let mut held = held.borrow_mut();
            held.retain(|entry| entry.strong_count() > 0);
            if let Some(entry) = held
                .iter()
                .filter_map(Weak::upgrade)
                .find(|entry| entry.document == document && entry.element == *element)
            {
                entry.holders.set(entry.holders.get() + 1);
                return Some(Self(entry));
            }
            let view = document.default_view()?;
            let styles = Rc::new(Styles {
                element: element.clone(),
                saved: RefCell::default(),
            });
            let writer = styles.clone();
            let watch = Rc::new(HitAreaWatch::new(element, move |insets, border| {
                writer.deliver(insets, border)
            })?);
            let checker = watch.clone();
            let click = listen_input(
                element,
                "click",
                move |event| {
                    if !checker.accepts(&event) {
                        event.prevent_default();
                        event.stop_immediate_propagation();
                    }
                    Ok(())
                },
                InputListenerOptions {
                    is_capture: true,
                    ..Default::default()
                },
            )
            .ok()?;
            let entry = Rc::new(Entry {
                element: element.clone(),
                document,
                view,
                holders: Cell::new(1),
                _watch: watch,
                _click: click,
                styles,
            });
            held.push(Rc::downgrade(&entry));
            Some(Self(entry))
        })
    }
}

impl Drop for TouchHitArea {
    fn drop(&mut self) {
        let entry = &self.0;
        entry.holders.set(entry.holders.get() - 1);
        if entry.holders.get() != 0 {
            return;
        }
        // A same-turn rebind should not remove or restore the shared CSS band.
        let pending = entry.clone();
        let task = Closure::<dyn FnMut()>::once_aborting(move || drop(pending)).into_js_value();
        entry.view.queue_microtask(task.unchecked_ref());
    }
}

impl Drop for Entry {
    fn drop(&mut self) {
        let _ = HELD.try_with(|held| held.borrow_mut().retain(|entry| entry.strong_count() > 0));
        let style = self.element.style();
        for property in self.styles.saved.borrow().iter() {
            if style.get_property_value(&property.name).as_deref() != Ok(property.written.as_str())
            {
                continue;
            }
            if property.original.is_empty() {
                let _ = style.remove_property(&property.name);
            } else {
                let _ = style.set_property_with_priority(
                    &property.name,
                    &property.original,
                    &property.priority,
                );
            }
        }
    }
}

impl Styles {
    fn deliver(&self, insets: [f64; 4], border: [f64; 4]) {
        let style = self.element.style();
        let mut saved = self.saved.borrow_mut();
        for (index, side) in ["top", "right", "bottom", "left"].into_iter().enumerate() {
            for (prefix, value) in [
                ("--astryx-hit-inset-", insets[index]),
                ("--_hit-border-", border[index]),
            ] {
                let name = format!("{prefix}{side}");
                let written = format!("{value}px");
                let current = style.get_property_value(&name).unwrap_or_default();
                if let Some(property) = saved.iter_mut().find(|property| property.name == name) {
                    property.written = written.clone();
                } else {
                    saved.push(Property {
                        priority: style.get_property_priority(&name),
                        name: name.clone(),
                        original: current.clone(),
                        written: written.clone(),
                    });
                }
                if current != written {
                    let _ = style.set_property(&name, &written);
                }
            }
        }
    }
}
