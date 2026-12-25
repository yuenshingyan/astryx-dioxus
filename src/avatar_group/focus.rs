use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use self::browser::use_group_focus as use_browser_group_focus;

pub(super) fn use_group_focus(
    owner: String,
    hint_id: String,
    has_interactive_items: Signal<bool>,
) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    {
        use_browser_group_focus(owner, hint_id, has_interactive_items)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (owner, hint_id, has_interactive_items);
        use_callback(|_: MountedEvent| {})
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use dioxus::prelude::*;
    use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen, throw_val};
    use web_sys::js_sys::{Array, Function, JsString, Object, Reflect, RegExp};
    use web_sys::{Element as DomElement, Event as DomEvent, Window, window};

    use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
    use crate::utils::node_type::is_element;

    #[wasm_bindgen]
    extern "C" {
        type GroupObserver;
        #[wasm_bindgen(method, structural, catch)]
        fn observe(
            this: &GroupObserver,
            root: &DomElement,
            options: &Object,
        ) -> Result<(), JsValue>;
        #[wasm_bindgen(method, structural)]
        fn disconnect(this: &GroupObserver);

        #[wasm_bindgen(extends = DomElement, js_name = Element)]
        type FocusableElement;
        #[wasm_bindgen(method, structural, catch, js_name = focus)]
        fn focus_element(this: &FocusableElement) -> Result<(), JsValue>;
    }

    struct Group {
        root: DomElement,
        view: Window,
        owner: String,
        hint_id: String,
        original_tabs: RefCell<Vec<(DomElement, Option<String>)>>,
        active: RefCell<Option<DomElement>>,
        has_interactive_items: Cell<bool>,
        publish: Callback<bool>,
    }

    fn event_element(event: &DomEvent) -> Option<DomElement> {
        event
            .target()
            .filter(|target| is_element(target.as_ref()))
            .map(|target| target.unchecked_into())
    }

    fn restore(item: &DomElement, value: Option<&str>) -> Result<(), JsValue> {
        match value {
            Some(value) => item.set_attribute("tabindex", value),
            None => item.remove_attribute("tabindex"),
        }
    }

    impl Group {
        fn items(&self) -> Result<Vec<DomElement>, JsValue> {
            let nodes = self
                .root
                .query_selector_all("[data-avatar-item][data-astryx-avatar-group-member]")?;
            let mut items = Vec::new();
            for index in 0..nodes.length() {
                let Some(node) = nodes.item(index) else {
                    continue;
                };
                let item: DomElement = node.unchecked_into();
                if item
                    .get_attribute("data-astryx-avatar-group-member")
                    .as_deref()
                    == Some(self.owner.as_str())
                    && !item.matches(":disabled,[aria-disabled=\"true\"]")?
                    && item.closest("[hidden],[inert]")?.is_none()
                {
                    items.push(item);
                }
            }
            Ok(items)
        }

        fn describe(&self, is_enabled: bool) -> Result<(), JsValue> {
            let current = self.root.get_attribute("aria-describedby");
            let parts = JsString::from(current.as_deref().unwrap_or_default())
                .split_by_pattern(&RegExp::new(r"\s+", ""));
            let ids: Vec<String> = parts
                .iter()
                .filter_map(|part| part.as_string())
                .filter(|part| !part.is_empty())
                .collect();
            if !is_enabled && !ids.contains(&self.hint_id) {
                return Ok(());
            }
            let mut ids: Vec<_> = ids.into_iter().filter(|id| id != &self.hint_id).collect();
            if is_enabled {
                ids.push(self.hint_id.clone());
            }
            let next = (!ids.is_empty()).then(|| ids.join(" "));
            if next != current {
                match next {
                    Some(next) => self.root.set_attribute("aria-describedby", &next)?,
                    None => self.root.remove_attribute("aria-describedby")?,
                }
            }
            Ok(())
        }

        fn sync(&self) -> Result<(), JsValue> {
            let items = self.items()?;
            let removed: Vec<_> = self
                .original_tabs
                .borrow()
                .iter()
                .filter(|(item, _)| !items.contains(item))
                .cloned()
                .collect();
            for (item, tab) in removed {
                restore(&item, tab.as_deref())?;
                self.original_tabs
                    .borrow_mut()
                    .retain(|(candidate, _)| candidate != &item);
            }
            let active = self
                .active
                .borrow()
                .clone()
                .filter(|item| items.contains(item))
                .or_else(|| items.first().cloned());
            self.active.replace(active.clone());
            for item in &items {
                if !self
                    .original_tabs
                    .borrow()
                    .iter()
                    .any(|(saved, _)| saved == item)
                {
                    let original = item.get_attribute("tabindex");
                    self.original_tabs
                        .borrow_mut()
                        .push((item.clone(), original));
                }
                let index = if active.as_ref() == Some(item) {
                    "0"
                } else {
                    "-1"
                };
                if item.get_attribute("tabindex").as_deref() != Some(index) {
                    item.set_attribute("tabindex", index)?;
                }
            }
            let has_items = !items.is_empty();
            if self.has_interactive_items.replace(has_items) != has_items {
                self.publish.call(has_items);
            }
            let hint = self
                .root
                .query_selector(&format!(":scope > #{}", self.hint_id))?
                .is_some();
            self.describe(has_items && hint)
        }

        fn focus(&self, event: &DomEvent) -> Result<(), JsValue> {
            if !event.default_prevented()
                && let Some(target) = event_element(event)
                && self.items()?.contains(&target)
            {
                self.active.replace(Some(target));
                self.sync()?;
            }
            Ok(())
        }

        fn key(&self, event: &DomEvent) -> Result<(), JsValue> {
            if event.default_prevented() {
                return Ok(());
            }
            for name in ["altKey", "ctrlKey", "metaKey", "shiftKey"] {
                if Reflect::get(event.as_ref(), &JsValue::from_str(name))?.as_bool() == Some(true) {
                    return Ok(());
                }
            }
            let Some(target) = event_element(event) else {
                return Ok(());
            };
            let items = self.items()?;
            let Some(index) = items.iter().position(|item| item == &target) else {
                return Ok(());
            };
            let Some(style) = self.view.get_computed_style(&self.root)? else {
                return Ok(());
            };
            let is_rtl = style.get_property_value("direction")? == "rtl";
            let key = Reflect::get(event.as_ref(), &"key".into())?.as_string();
            let forward = if index + 1 == items.len() {
                0
            } else {
                index + 1
            };
            let backward = if index == 0 {
                items.len() - 1
            } else {
                index - 1
            };
            let next = match key.as_deref() {
                Some("Home") => 0,
                Some("End") => items.len() - 1,
                Some("ArrowLeft") => {
                    if is_rtl {
                        forward
                    } else {
                        backward
                    }
                }
                Some("ArrowRight") => {
                    if is_rtl {
                        backward
                    } else {
                        forward
                    }
                }
                _ => return Ok(()),
            };
            event.prevent_default();
            let next = items[next].clone();
            self.active.replace(Some(next.clone()));
            self.sync()?;
            next.unchecked_ref::<FocusableElement>().focus_element()
        }
    }

    struct GroupBinding {
        state: Rc<Group>,
        observer: GroupObserver,
        listeners: Vec<InputSubscription>,
        _callback: Closure<dyn Fn(Array)>,
    }

    impl GroupBinding {
        fn attach(
            owner: &str,
            hint_id: &str,
            event: &MountedEvent,
            publish: Callback<bool>,
        ) -> Option<Self> {
            let data = event.data();
            let document = data
                .downcast::<DomElement>()
                .and_then(|root| root.owner_document())
                .or_else(|| window().and_then(|view| view.document()))?;
            let nodes = document
                .query_selector_all("[data-astryx-avatar-group]")
                .ok()?;
            let root = (0..nodes.length())
                .filter_map(|index| nodes.item(index))
                .map(|node| node.unchecked_into::<DomElement>())
                .find(|root| {
                    root.get_attribute("data-astryx-avatar-group").as_deref() == Some(owner)
                })?;
            let view = document.default_view()?;
            let state = Rc::new(Group {
                root,
                view: view.clone(),
                owner: owner.to_owned(),
                hint_id: hint_id.to_owned(),
                original_tabs: RefCell::new(Vec::new()),
                active: RefCell::new(None),
                has_interactive_items: Cell::new(false),
                publish,
            });
            let current = Rc::downgrade(&state);
            let callback = Closure::<dyn Fn(Array)>::own_aborting(move |_| {
                let result = current.upgrade().map_or(Ok(()), |current| current.sync());
                if let Err(error) = result {
                    throw_val(error);
                }
            });
            let constructor = Reflect::get(view.as_ref(), &"MutationObserver".into()).ok()?;
            if !constructor.is_function() {
                return None;
            }
            let observer: GroupObserver = Reflect::construct(
                constructor.unchecked_ref::<Function>(),
                &Array::of1(callback.as_ref()),
            )
            .ok()?
            .unchecked_into();
            let mut binding = Self {
                state,
                observer,
                listeners: Vec::new(),
                _callback: callback,
            };
            for (name, is_key) in [("focusin", false), ("keydown", true)] {
                let current = Rc::downgrade(&binding.state);
                let listener = listen_input(
                    document.as_ref(),
                    name,
                    move |event| {
                        if let Some(current) = current.upgrade() {
                            if is_key {
                                current.key(&event)?;
                            } else {
                                current.focus(&event)?;
                            }
                        }
                        Ok(())
                    },
                    InputListenerOptions::default(),
                )
                .ok()?;
                binding.listeners.push(listener);
            }
            let options = Object::new();
            for name in ["childList", "subtree", "attributes"] {
                Reflect::set(&options, &JsValue::from_str(name), &JsValue::TRUE).ok()?;
            }
            let filter = Array::new();
            for name in [
                "data-avatar-item",
                "data-astryx-avatar-group-member",
                "aria-describedby",
                "aria-disabled",
                "disabled",
                "hidden",
                "inert",
                "tabindex",
            ] {
                filter.push(&name.into());
            }
            Reflect::set(&options, &"attributeFilter".into(), &filter).ok()?;
            binding
                .observer
                .observe(&binding.state.root, &options)
                .ok()?;
            binding.state.sync().ok()?;
            Some(binding)
        }
    }

    impl Drop for GroupBinding {
        fn drop(&mut self) {
            self.observer.disconnect();
            self.listeners.clear();
            let originals = self.state.original_tabs.take();
            for (item, tab) in originals {
                let _ = restore(&item, tab.as_deref());
            }
            let _ = self.state.describe(false);
        }
    }

    pub(super) fn use_group_focus(
        owner: String,
        hint_id: String,
        mut has_items: Signal<bool>,
    ) -> EventHandler<MountedEvent> {
        let mut mounted = use_signal(|| None::<MountedEvent>);
        let publish = use_callback(move |next| has_items.set(next));
        let binding = use_hook(|| Rc::new(RefCell::new(None::<GroupBinding>)));
        let cleanup = binding.clone();
        use_drop(move || {
            let previous = cleanup.borrow_mut().take();
            drop(previous);
        });
        use_effect(use_reactive(&(owner, hint_id), move |(owner, hint_id)| {
            let event = mounted();
            let previous = binding.borrow_mut().take();
            drop(previous);
            if let Some(event) = event {
                binding.replace(GroupBinding::attach(&owner, &hint_id, &event, publish));
            }
        }));
        use_callback(move |event: MountedEvent| mounted.set(Some(event)))
    }
}
