use std::cell::RefCell;
use std::rc::{Rc, Weak};

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Document, Element, Window};

#[wasm_bindgen]
extern "C" {
    type ResizeObserver;

    #[wasm_bindgen(method, structural, catch, js_name = observe)]
    fn observe_default(this: &ResizeObserver, target: &Element) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = observe)]
    fn observe_box(
        this: &ResizeObserver,
        target: &Element,
        options: &Object,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural)]
    fn unobserve(this: &ResizeObserver, target: &Element);

    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &ResizeObserver);

    /// An entry reported by the browser's ResizeObserver.
    #[derive(Clone)]
    pub(crate) type ResizeObserverEntry;

    #[wasm_bindgen(method, getter, structural)]
    pub(crate) fn target(this: &ResizeObserverEntry) -> Element;

    #[wasm_bindgen(method, getter, structural, js_name = contentRect)]
    pub(crate) fn content_rect(this: &ResizeObserverEntry) -> ResizeContentRect;

    #[wasm_bindgen(js_name = DOMRectReadOnly)]
    pub(crate) type ResizeContentRect;

    #[wasm_bindgen(method, getter, structural)]
    pub(crate) fn width(this: &ResizeContentRect) -> f64;
}

#[derive(Clone, Copy)]
pub(crate) enum ResizeBox {
    Content,
    Border,
}

/// A dedicated observer for controllers that need their own target or box policy.
pub(crate) struct ResizeObservation {
    observer: ResizeObserver,
    _callback: Closure<dyn Fn(Array)>,
}

impl ResizeObservation {
    pub(crate) fn new(view: &Window, callback: impl Fn(Array) + 'static) -> Option<Self> {
        let constructor: Function = Reflect::get(view.as_ref(), &"ResizeObserver".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let callback = Closure::own_aborting(callback);
        let args = Array::of1(callback.as_js_value());
        let observer = Reflect::construct(&constructor, &args)
            .ok()?
            .unchecked_into();
        Some(Self {
            observer,
            _callback: callback,
        })
    }

    pub(crate) fn observe(&self, target: &Element, resize_box: ResizeBox) {
        match resize_box {
            ResizeBox::Content => {
                let _ = self.observer.observe_default(target);
            }
            ResizeBox::Border => {
                let options = Object::new();
                let _ = Reflect::set(&options, &"box".into(), &"border-box".into());
                let _ = self.observer.observe_box(target, &options);
            }
        }
    }

    pub(crate) fn unobserve(&self, target: &Element) {
        self.observer.unobserve(target);
    }

    pub(crate) fn disconnect(&self) {
        self.observer.disconnect();
    }
}

impl Drop for ResizeObservation {
    fn drop(&mut self) {
        self.disconnect();
    }
}

/// Distinguishes an immediate read from a native delivery and a late subscription's retry.
pub(crate) enum ResizeNotification {
    Initial(Element),
    Layout(ResizeObserverEntry),
    AlreadyObserved,
}

pub(crate) type ResizeCallback = Rc<dyn Fn(ResizeNotification)>;

struct Registration {
    callback: ResizeCallback,
    count: usize,
}

struct Target {
    element: Element,
    registrations: Vec<Registration>,
}

struct SharedObserver {
    document: Document,
    observer: Option<ResizeObservation>,
    targets: RefCell<Vec<Target>>,
}

impl SharedObserver {
    fn new(document: Document) -> Rc<Self> {
        Rc::new_cyclic(|weak: &Weak<Self>| {
            let weak = weak.clone();
            let observer = document.default_view().and_then(|view| {
                ResizeObservation::new(&view, move |entries| {
                    let Some(shared) = weak.upgrade() else { return };
                    for entry in entries.iter() {
                        let entry: ResizeObserverEntry = entry.unchecked_into();
                        let target = entry.target();
                        let callbacks: Vec<_> = shared
                            .targets
                            .borrow()
                            .iter()
                            .find(|current| current.element == target)
                            .into_iter()
                            .flat_map(|target| &target.registrations)
                            .map(|registration| registration.callback.clone())
                            .collect();
                        for callback in callbacks {
                            callback(ResizeNotification::Layout(entry.clone()));
                        }
                    }
                })
            });
            Self {
                document,
                observer,
                targets: RefCell::new(Vec::new()),
            }
        })
    }

    fn register(&self, element: &Element, callback: &ResizeCallback) -> bool {
        let mut targets = self.targets.borrow_mut();
        let was_observed = if let Some(target) = targets.iter_mut().find(|t| t.element == *element)
        {
            match target
                .registrations
                .iter_mut()
                .find(|registration| Rc::ptr_eq(&registration.callback, callback))
            {
                Some(registration) => registration.count += 1,
                None => target.registrations.push(Registration {
                    callback: callback.clone(),
                    count: 1,
                }),
            }
            true
        } else {
            targets.push(Target {
                element: element.clone(),
                registrations: vec![Registration {
                    callback: callback.clone(),
                    count: 1,
                }],
            });
            false
        };
        if let Some(observer) = &self.observer {
            observer.observe(element, ResizeBox::Content);
        }
        was_observed
    }

    fn unregister(&self, element: &Element, callback: &ResizeCallback) {
        let mut targets = self.targets.borrow_mut();
        let Some(index) = targets.iter().position(|target| target.element == *element) else {
            return;
        };
        let registrations = &mut targets[index].registrations;
        registrations.retain_mut(|registration| {
            if Rc::ptr_eq(&registration.callback, callback) {
                registration.count -= 1;
            }
            registration.count != 0
        });
        if registrations.is_empty() {
            targets.remove(index);
            if let Some(observer) = &self.observer {
                observer.unobserve(element);
                if targets.is_empty() {
                    observer.disconnect();
                }
            }
        }
    }
}

thread_local! {
    static OBSERVERS: RefCell<Vec<Weak<SharedObserver>>> = const { RefCell::new(Vec::new()) };
}

/// Releases one registration without removing other subscribers of the same target or callback.
pub(crate) struct ResizeSubscription {
    shared: Rc<SharedObserver>,
    element: Element,
    callback: ResizeCallback,
    _lifetime: Rc<()>,
}

impl Drop for ResizeSubscription {
    fn drop(&mut self) {
        self.shared.unregister(&self.element, &self.callback);
        if self.shared.targets.borrow().is_empty() {
            let owner = Rc::downgrade(&self.shared);
            let _ = OBSERVERS.try_with(|observers| {
                observers
                    .borrow_mut()
                    .retain(|observer| !observer.ptr_eq(&owner));
            });
        }
    }
}

/// Observes an element through the single, registration-counted observer for its document.
/// `should_wait_for_layout` skips the immediate read and retries late subscriptions in a microtask.
pub(crate) fn observe_resize(
    element: &Element,
    callback: ResizeCallback,
    should_wait_for_layout: bool,
) -> Option<ResizeSubscription> {
    let document = element.owner_document()?;
    let shared = OBSERVERS.with(|observers| {
        let mut observers = observers.borrow_mut();
        observers.retain(|observer| observer.strong_count() != 0);
        if let Some(shared) = observers
            .iter()
            .filter_map(Weak::upgrade)
            .find(|shared| shared.document == document)
        {
            shared
        } else {
            let shared = SharedObserver::new(document);
            observers.push(Rc::downgrade(&shared));
            shared
        }
    });
    let was_observed = shared.register(element, &callback);
    let lifetime = Rc::new(());
    if !should_wait_for_layout {
        callback(ResizeNotification::Initial(element.clone()));
    } else if was_observed && let Some(view) = shared.document.default_view() {
        let active = Rc::downgrade(&lifetime);
        let callback = Rc::downgrade(&callback);
        let task = Closure::once_into_js(move || {
            if active.upgrade().is_some()
                && let Some(callback) = callback.upgrade()
            {
                callback(ResizeNotification::AlreadyObserved);
            }
        });
        view.queue_microtask(task.unchecked_ref());
    }
    Some(ResizeSubscription {
        shared,
        element: element.clone(),
        callback,
        _lifetime: lifetime,
    })
}
