use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect, Set, Symbol};
use web_sys::{Document, Element, Event, EventTarget, window};

use super::SystemSource;

const ROOT_NAME_ATTR: &str = "data-astryx-theme";
const DARK_PREFERENCE_QUERY: &str = "(prefers-color-scheme: dark)";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = MutationObserver)]
    #[derive(Clone)]
    type MutationObserver;

    #[wasm_bindgen(constructor, catch)]
    fn new(callback: &Function) -> Result<MutationObserver, JsValue>;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);

    #[wasm_bindgen(extends = Document, js_name = Document)]
    type DocumentWithHead;

    #[wasm_bindgen(method, getter, structural)]
    fn head(this: &DocumentWithHead) -> Option<Element>;

    #[wasm_bindgen(extends = Element, js_name = HTMLLinkElement)]
    type LinkElement;
}

fn observation_options(flags: &[&str], attributes: &[&str]) -> Object {
    let options = Object::new();
    for flag in flags {
        let _ = Reflect::set(&options, &(*flag).into(), &JsValue::TRUE);
    }
    if !attributes.is_empty() {
        let filter = attributes
            .iter()
            .map(|name| JsValue::from_str(name))
            .collect::<Array>();
        let _ = Reflect::set(&options, &"attributeFilter".into(), &filter);
    }
    options
}

pub(super) struct RootNameWatch {
    root: Element,
    key: Symbol,
    store: RootNameStore,
    listener: Closure<dyn Fn(JsValue)>,
}

struct RootNameStore {
    listeners: Set,
    observer: Option<MutationObserver>,
    stop: Option<Function>,
}

impl RootNameStore {
    fn for_root(root: &Element, key: &Symbol) -> Option<Self> {
        let existing = Reflect::get(root.as_ref(), key.as_ref()).ok()?;
        if !existing.is_null() && !existing.is_undefined() {
            let listeners = Reflect::get(&existing, &"listeners".into())
                .ok()?
                .dyn_into()
                .ok()?;
            let observer = Reflect::get(&existing, &"observer".into())
                .ok()?
                .dyn_into()
                .ok();
            let stop = Reflect::get(&existing, &"stop".into())
                .ok()?
                .dyn_into()
                .ok();
            return Some(Self {
                listeners,
                observer,
                stop,
            });
        }

        // The root owns the store so separately instantiated WASM copies share
        // one observer and the last listener can disconnect it.
        let listeners = Set::new(&JsValue::UNDEFINED);
        let listeners_to_notify = listeners.clone();
        let root_to_read = root.clone();
        let publish = Closure::<dyn Fn()>::own_aborting(move || {
            let name = root_name_value(&root_to_read);
            listeners_to_notify.for_each(&mut |listener, _, _| {
                if let Some(listener) = listener.dyn_ref::<Function>() {
                    let _ = listener.call1(&JsValue::UNDEFINED, &name);
                }
            });
        });
        let observer = MutationObserver::new(publish.as_js_value().unchecked_ref())
            .ok()
            .filter(|observer| {
                let options = observation_options(&["attributes"], &[ROOT_NAME_ATTR]);
                observer.observe(root, &options).is_ok()
            });
        let stop = observer.clone().map(|observer| {
            // Any WASM copy can release the first copy's callback on last unsubscribe.
            Closure::once_into_js(move || {
                observer.disconnect();
                drop(publish);
            })
            .unchecked_into::<Function>()
        });
        let store = Object::new();
        let null = JsValue::NULL;
        let observer_value = observer.as_ref().map_or(&null, AsRef::as_ref);
        let stop_value = stop.as_ref().map_or(&null, AsRef::as_ref);
        let is_registered = [
            ("listeners", listeners.as_ref()),
            ("observer", observer_value),
            ("stop", stop_value),
        ]
        .into_iter()
        .all(|(name, value)| matches!(Reflect::set(&store, &name.into(), value), Ok(true)))
            && matches!(Reflect::set(root.as_ref(), key.as_ref(), &store), Ok(true));
        let watch = Self {
            listeners,
            observer,
            stop,
        };
        if !is_registered {
            watch.disconnect();
            return None;
        }
        Some(watch)
    }

    fn disconnect(&self) {
        if let Some(stop) = &self.stop {
            let _ = stop.call0(&JsValue::UNDEFINED);
        } else if let Some(observer) = &self.observer {
            observer.disconnect();
        }
    }
}

fn root_name_value(root: &Element) -> JsValue {
    root.get_attribute(ROOT_NAME_ATTR)
        .map_or(JsValue::NULL, |name| JsValue::from_str(&name))
}

impl RootNameWatch {
    pub(super) fn subscribe(publish: impl Fn(Option<String>) + 'static) -> Option<Self> {
        let root = window()?.document()?.document_element()?;
        let key = Symbol::for_("astryx.dioxus.rootThemeName");
        let store = RootNameStore::for_root(&root, &key)?;
        publish(root.get_attribute(ROOT_NAME_ATTR));
        let listener = Closure::<dyn Fn(JsValue)>::own_aborting(move |name: JsValue| {
            publish(name.as_string())
        });
        store.listeners.add(listener.as_js_value());
        Some(Self {
            root,
            key,
            store,
            listener,
        })
    }
}

impl Drop for RootNameWatch {
    fn drop(&mut self) {
        self.store.listeners.delete(self.listener.as_js_value());
        if self.store.listeners.size() == 0 {
            self.store.disconnect();
            let _ =
                Reflect::delete_property(self.root.unchecked_ref::<Object>(), self.key.as_ref());
        }
    }
}

struct EventListener {
    target: EventTarget,
    event: &'static str,
    is_capture: bool,
    callback: Closure<dyn Fn(Event)>,
}

impl EventListener {
    fn new(
        target: EventTarget,
        event: &'static str,
        is_capture: bool,
        callback: impl Fn(Event) + 'static,
    ) -> Option<Self> {
        let callback = Closure::<dyn Fn(Event)>::own_aborting(callback);
        target
            .add_event_listener_with_callback_and_bool(
                event,
                callback.as_js_value().unchecked_ref(),
                is_capture,
            )
            .ok()?;
        Some(Self {
            target,
            event,
            is_capture,
            callback,
        })
    }
}

impl Drop for EventListener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.event,
            self.callback.as_js_value().unchecked_ref(),
            self.is_capture,
        );
    }
}

struct PageObservation {
    observer: MutationObserver,
    _callback: Closure<dyn Fn()>,
}

impl PageObservation {
    fn new(document: &Document, root: &Element, publish: Rc<dyn Fn()>) -> Option<Self> {
        let callback = Closure::<dyn Fn()>::own_aborting(move || publish());
        let observer = MutationObserver::new(callback.as_js_value().unchecked_ref()).ok()?;
        let watch = Self {
            observer,
            _callback: callback,
        };
        watch
            .observer
            .observe(root, &observation_options(&["attributes"], &[]))
            .ok()?;
        if let Some(head) = document.unchecked_ref::<DocumentWithHead>().head() {
            let options = observation_options(
                &["childList", "subtree", "characterData", "attributes"],
                &["href", "media", "disabled", "rel"],
            );
            watch.observer.observe(&head, &options).ok()?;
        }
        Some(watch)
    }
}

impl Drop for PageObservation {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

pub(super) struct SchemeWatch {
    _preference: Option<EventListener>,
    _page: Option<PageObservation>,
    _load: Option<EventListener>,
}

impl SchemeWatch {
    pub(super) fn subscribe(
        source: SystemSource,
        on_change: impl Fn(bool) + 'static,
    ) -> Option<Self> {
        let view = window()?;
        let document = view.document()?;
        let root = document.document_element()?;
        let media = view.match_media(DARK_PREFERENCE_QUERY).ok().flatten();
        let preference = media.clone();
        let page_root = root.clone();
        let publish: Rc<dyn Fn()> = Rc::new(move || {
            let forced = (source == SystemSource::Root)
                .then(|| page_root.get_attribute("data-theme"))
                .flatten();
            let is_dark = match forced.as_deref() {
                Some("dark") => true,
                Some("light") => false,
                _ => {
                    let scheme = (source != SystemSource::Preference)
                        .then(|| view.get_computed_style(&page_root).ok().flatten())
                        .flatten()
                        .and_then(|style| style.get_property_value("color-scheme").ok());
                    scheme
                        .as_deref()
                        .and_then(single_scheme_is_dark)
                        .unwrap_or_else(|| preference.as_ref().is_some_and(|media| media.matches()))
                }
            };
            on_change(is_dark);
        });

        let on_preference = publish.clone();
        let preference = media.and_then(|media| {
            EventListener::new(media.into(), "change", false, move |_| on_preference())
        });
        let (page, load) = if source == SystemSource::Preference {
            (None, None)
        } else {
            let page = PageObservation::new(&document, &root, publish.clone());
            let on_load = publish.clone();
            // Load does not bubble, but a stylesheet may change the cascade
            // after the head mutation that inserted its link.
            let load = EventListener::new(document.into(), "load", true, move |event| {
                if event
                    .target()
                    .is_some_and(|target| target.is_instance_of::<LinkElement>())
                {
                    on_load();
                }
            });
            (page, load)
        };
        publish();
        Some(Self {
            _preference: preference,
            _page: page,
            _load: load,
        })
    }
}

fn single_scheme_is_dark(scheme: &str) -> Option<bool> {
    let (mut has_light, mut has_dark) = (false, false);
    for name in scheme.split_ascii_whitespace() {
        match name {
            "light" => has_light = true,
            "dark" => has_dark = true,
            _ => {}
        }
    }
    (has_light != has_dark).then_some(has_dark)
}
