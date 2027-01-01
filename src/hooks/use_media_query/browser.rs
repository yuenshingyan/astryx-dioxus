use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::{Event, MediaQueryList, window};

type Reader = Rc<dyn Fn(bool)>;
type Readers = Rc<RefCell<BTreeMap<usize, Reader>>>;

thread_local! {
    static WATCHES: RefCell<BTreeMap<Rc<str>, Weak<Watch>>> = const { RefCell::new(BTreeMap::new()) };
}

// This binds the browser's legacy Safari API, not a project JavaScript module.
#[wasm_bindgen]
extern "C" {
    type LegacyMediaQueryList;

    #[wasm_bindgen(method, catch, js_name = addListener)]
    fn add_legacy_listener(
        this: &LegacyMediaQueryList,
        reader: &Closure<dyn FnMut(Event)>,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(method, catch, js_name = removeListener)]
    fn remove_legacy_listener(
        this: &LegacyMediaQueryList,
        reader: &Closure<dyn FnMut(Event)>,
    ) -> Result<(), JsValue>;
}

enum Listener {
    Change(Closure<dyn FnMut(Event)>),
    Legacy(Closure<dyn FnMut(Event)>),
    Static,
}

struct Watch {
    query: Rc<str>,
    list: MediaQueryList,
    readers: Readers,
    next_id: Cell<usize>,
    listener: Listener,
}

impl Watch {
    fn create(query: Rc<str>) -> Option<Rc<Self>> {
        let list = window()?.match_media(&query).ok()??;
        let readers = Readers::default();
        let active = readers.clone();
        let current = list.clone();
        let on_change = Closure::<dyn FnMut(Event)>::new(move |_| {
            // A reader can remove itself or another reader during notification.
            // Never retain the registry borrow while calling application code.
            let snapshot = active
                .borrow()
                .iter()
                .map(|(&id, reader)| (id, reader.clone()))
                .collect::<Vec<_>>();
            for (id, reader) in snapshot {
                if active.borrow().contains_key(&id) {
                    reader(current.matches());
                }
            }
        });
        let listener = if list
            .add_event_listener_with_callback("change", on_change.as_ref().unchecked_ref())
            .is_ok()
        {
            Listener::Change(on_change)
        } else if list
            .unchecked_ref::<LegacyMediaQueryList>()
            .add_legacy_listener(&on_change)
            .is_ok()
        {
            Listener::Legacy(on_change)
        } else {
            Listener::Static
        };
        Some(Rc::new(Self {
            query,
            list,
            readers,
            next_id: Cell::new(0),
            listener,
        }))
    }

    fn subscribe(self: Rc<Self>, reader: Reader) -> Subscription {
        let id = self.next_id.get();
        let Some(next_id) = id.checked_add(1) else {
            panic!("Media query reader identities exhausted");
        };
        self.next_id.set(next_id);
        self.readers.borrow_mut().insert(id, reader.clone());
        reader(self.list.matches());
        Subscription { watch: self, id }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        match &self.listener {
            Listener::Change(reader) => {
                let _ = self
                    .list
                    .remove_event_listener_with_callback("change", reader.as_ref().unchecked_ref());
            }
            Listener::Legacy(reader) => {
                let _ = self
                    .list
                    .unchecked_ref::<LegacyMediaQueryList>()
                    .remove_legacy_listener(reader);
            }
            Listener::Static => {}
        }
        WATCHES.with(|watches| {
            watches.borrow_mut().remove(&self.query);
        });
    }
}

struct Subscription {
    watch: Rc<Watch>,
    id: usize,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        self.watch.readers.borrow_mut().remove(&self.id);
    }
}

fn subscribe(query: Rc<str>, reader: Reader) -> Option<Subscription> {
    let existing = WATCHES.with(|watches| watches.borrow().get(&query).and_then(Weak::upgrade));
    let watch = if let Some(existing) = existing {
        existing
    } else {
        let Some(watch) = Watch::create(query.clone()) else {
            reader(false);
            return None;
        };
        WATCHES.with(|watches| {
            watches.borrow_mut().insert(query, Rc::downgrade(&watch));
        });
        watch
    };
    Some(watch.subscribe(reader))
}

pub(super) fn use_browser_query(query: &str) -> bool {
    let result = use_signal(|| None::<(Rc<str>, bool)>);
    let active = use_hook(|| Rc::new(RefCell::new(None::<Subscription>)));
    let cleanup = active.clone();
    use_drop(move || {
        let previous = cleanup.borrow_mut().take();
        drop(previous);
    });

    let query = Rc::<str>::from(query);
    use_effect(use_reactive(&query, move |query| {
        let previous = active.borrow_mut().take();
        drop(previous);
        let key = query.clone();
        let reader: Reader = Rc::new(move |is_matching| {
            let mut result = result;
            result.set(Some((key.clone(), is_matching)));
        });
        let next = subscribe(query, reader);
        *active.borrow_mut() = next;
    }));

    // Do not expose the previous query's answer before the new effect runs.
    result
        .read()
        .as_ref()
        .is_some_and(|(key, is_matching)| key == &query && *is_matching)
}
