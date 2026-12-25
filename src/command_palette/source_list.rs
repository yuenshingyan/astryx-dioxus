use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use self::browser::use_source_list as use_browser_source_list;

pub(super) fn use_source_list(
    id: String,
    is_open: bool,
    scroll_target: Option<String>,
    on_hover: Callback<String>,
) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    {
        use_browser_source_list(id, is_open, scroll_target, on_hover)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (id, is_open, scroll_target, on_hover);
        use_callback(|_: MountedEvent| {})
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::prelude::*;
    use wasm_bindgen::{JsCast, prelude::wasm_bindgen};
    use web_sys::{Element as DomElement, window};

    use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
    use crate::utils::node_type::is_element;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(extends = DomElement, js_name = Element)]
        type ListElement;
        #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
        fn bounds(this: &ListElement) -> Bounds;
        #[wasm_bindgen(method, getter, structural, js_name = scrollTop)]
        fn scroll_top(this: &ListElement) -> f64;
        #[wasm_bindgen(method, setter, structural, js_name = scrollTop)]
        fn set_scroll_top(this: &ListElement, value: f64);

        type Bounds;
        #[wasm_bindgen(method, getter, structural)]
        fn top(this: &Bounds) -> f64;
        #[wasm_bindgen(method, getter, structural)]
        fn bottom(this: &Bounds) -> f64;
    }

    struct SourceList {
        list: DomElement,
        _hover: InputSubscription,
    }

    impl SourceList {
        fn attach(id: &str, event: &MountedEvent, on_hover: Callback<String>) -> Option<Rc<Self>> {
            let data = event.data();
            let document = data
                .downcast::<DomElement>()
                .and_then(|element| element.owner_document())
                .or_else(|| window().and_then(|view| view.document()))?;
            let list = document.get_element_by_id(id)?;
            let root = list.clone();
            let hover = listen_input(
                list.as_ref(),
                "mouseover",
                move |event| {
                    let Some(target) = event.target().filter(|target| is_element(target.as_ref()))
                    else {
                        return Ok(());
                    };
                    let option = target
                        .unchecked_into::<DomElement>()
                        .closest("[role=\"option\"]")?;
                    if let Some(option) = option
                        && root.contains(Some(&option))
                        && option.get_attribute("aria-disabled").as_deref() != Some("true")
                        && let Some(value) = option.get_attribute("data-value")
                    {
                        on_hover.call(value);
                    }
                    Ok(())
                },
                InputListenerOptions::default(),
            )
            .ok()?;
            Some(Rc::new(Self {
                list,
                _hover: hover,
            }))
        }

        fn scroll_to(&self, id: &str) {
            let Some(option) = self
                .list
                .owner_document()
                .and_then(|document| document.get_element_by_id(id))
            else {
                return;
            };
            if !self.list.contains(Some(&option)) || self.list.client_height() == 0 {
                return;
            }
            let list = self.list.unchecked_ref::<ListElement>();
            let bounds = list.bounds();
            let row = option.unchecked_ref::<ListElement>().bounds();
            let top = bounds.top() + f64::from(self.list.client_top());
            let bottom = top + f64::from(self.list.client_height());
            // Scroll only the result viewport, never its inline host page.
            if row.top() < top {
                list.set_scroll_top(list.scroll_top() + row.top() - top);
            } else if row.bottom() > bottom {
                list.set_scroll_top(list.scroll_top() + row.bottom() - bottom);
            }
        }
    }

    pub(super) fn use_source_list(
        id: String,
        is_open: bool,
        scroll_target: Option<String>,
        on_hover: Callback<String>,
    ) -> EventHandler<MountedEvent> {
        let mut mounted = use_signal(|| None::<MountedEvent>);
        let mut binding_revision = use_signal(|| 0_u64);
        let owner = use_hook(|| Rc::new(RefCell::new(None::<Rc<SourceList>>)));
        let cleanup = owner.clone();
        use_drop(move || {
            let previous = cleanup.borrow_mut().take();
            drop(previous);
        });
        let binding = owner.clone();
        use_effect(use_reactive(&id, move |id| {
            let event = mounted();
            let previous = binding.borrow_mut().take();
            drop(previous);
            if let Some(event) = event {
                binding.replace(SourceList::attach(&id, &event, on_hover));
            }
            let next = binding_revision.peek().wrapping_add(1);
            binding_revision.set(next);
        }));
        use_effect(use_reactive(
            &(is_open, scroll_target),
            move |(is_open, target)| {
                let _ = binding_revision();
                let current = owner.borrow().clone();
                if is_open && let (Some(current), Some(target)) = (current, target) {
                    current.scroll_to(&target);
                }
            },
        ));
        use_callback(move |event: MountedEvent| mounted.set(Some(event)))
    }
}
