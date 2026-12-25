use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use self::browser::use_current_marker as use_browser_current_marker;

pub(super) fn use_current_marker(id: String) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    {
        use_browser_current_marker(id)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = id;
        use_callback(|_: MountedEvent| {})
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::prelude::*;
    use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
    use web_sys::Element as DomElement;
    use web_sys::js_sys::{Array, Function, Object, Reflect};

    #[wasm_bindgen]
    extern "C" {
        type CurrentObserver;

        #[wasm_bindgen(method, structural, catch)]
        fn observe(
            this: &CurrentObserver,
            element: &DomElement,
            options: &Object,
        ) -> Result<(), JsValue>;

        #[wasm_bindgen(method, structural)]
        fn disconnect(this: &CurrentObserver);
    }

    struct CurrentState {
        item: DomElement,
        list: DomElement,
        owned: RefCell<Option<DomElement>>,
    }

    fn marks_page(element: &DomElement) -> bool {
        element.get_attribute("aria-current").as_deref() == Some("page")
    }

    fn content_root(element: &DomElement) -> Option<DomElement> {
        element
            .query_selector(":scope > .astryx-breadcrumb-item__content")
            .ok()
            .flatten()
    }

    impl CurrentState {
        fn release(&self) {
            let owned = self.owned.borrow_mut().take();
            if let Some(owned) = owned
                && marks_page(&owned)
                && owned
                    .parent_element()
                    .and_then(|parent| parent.get_attribute("data-current"))
                    .as_deref()
                    != Some("current")
            {
                let _ = owned.remove_attribute("aria-current");
            }
        }

        fn update(&self) {
            if self.list.last_element_child().as_ref() != Some(&self.item)
                || self.item.get_attribute("data-current").as_deref() != Some("auto")
            {
                self.release();
                return;
            }
            let next = content_root(&self.item);
            let owned = self.owned.borrow().clone();
            let mut child = self.list.first_element_child();
            let mut has_current = false;
            while let Some(crumb) = child {
                let root = content_root(&crumb);
                if crumb.get_attribute("data-current").as_deref() == Some("current")
                    || marks_page(&crumb)
                    || (root != owned && root.as_ref().is_some_and(marks_page))
                {
                    has_current = true;
                    break;
                }
                child = crumb.next_element_sibling();
            }
            if owned != next || has_current {
                self.release();
            }
            // A router owns any value it supplied, even a value other than page.
            if !has_current
                && let Some(next) = next
                && !next.has_attribute("aria-current")
                && next.set_attribute("aria-current", "page").is_ok()
            {
                self.owned.replace(Some(next));
            }
        }
    }

    struct CurrentMarker {
        state: Rc<CurrentState>,
        observer: CurrentObserver,
        _callback: Closure<dyn Fn(Array)>,
    }

    impl CurrentMarker {
        fn new(id: &str, event: &MountedEvent) -> Option<Self> {
            let data = event.data();
            let document = data.downcast::<DomElement>()?.owner_document()?;
            // Resolve after caller-owned mounted callbacks, including router
            // root replacements, without interpolating untrusted CSS syntax.
            let candidates = document
                .query_selector_all("[data-astryx-breadcrumb-item]")
                .ok()?;
            let item = (0..candidates.length())
                .filter_map(|index| candidates.item(index))
                .map(|node| node.unchecked_into::<DomElement>())
                .find(|element| {
                    element
                        .get_attribute("data-astryx-breadcrumb-item")
                        .as_deref()
                        == Some(id)
                })?;
            let list = item
                .parent_element()
                .filter(|list| list.matches("ol").unwrap_or(false))?;
            let view = document.default_view()?;
            let constructor = Reflect::get(view.as_ref(), &"MutationObserver".into()).ok()?;
            if !constructor.is_function() {
                return None;
            }
            let state = Rc::new(CurrentState {
                item,
                list,
                owned: RefCell::new(None),
            });
            let current = Rc::downgrade(&state);
            let callback = Closure::<dyn Fn(Array)>::own_aborting(move |_| {
                if let Some(current) = current.upgrade() {
                    current.update();
                }
            });
            let observer: CurrentObserver = Reflect::construct(
                constructor.unchecked_ref::<Function>(),
                &Array::of1(callback.as_ref()),
            )
            .ok()?
            .unchecked_into();
            let options = Object::new();
            for name in ["childList", "subtree", "attributes"] {
                Reflect::set(&options, &JsValue::from_str(name), &JsValue::TRUE).ok()?;
            }
            let filter = Array::of3(
                &"data-current".into(),
                &"class".into(),
                &"aria-current".into(),
            );
            Reflect::set(&options, &"attributeFilter".into(), &filter).ok()?;
            observer.observe(&state.list, &options).ok()?;
            let marker = Self {
                state,
                observer,
                _callback: callback,
            };
            marker.state.update();
            Some(marker)
        }
    }

    impl Drop for CurrentMarker {
        fn drop(&mut self) {
            self.observer.disconnect();
            self.state.release();
        }
    }

    pub(super) fn use_current_marker(id: String) -> EventHandler<MountedEvent> {
        let mut mounted = use_signal(|| None::<MountedEvent>);
        let marker = use_hook(|| Rc::new(RefCell::new(None::<CurrentMarker>)));
        let cleanup = marker.clone();
        use_drop(move || {
            let previous = cleanup.borrow_mut().take();
            drop(previous);
        });
        use_effect(move || {
            let current = mounted();
            let previous = marker.borrow_mut().take();
            drop(previous);
            if let Some(event) = current {
                marker.replace(CurrentMarker::new(&id, &event));
            }
        });
        use_callback(move |event: MountedEvent| mounted.set(Some(event)))
    }
}
