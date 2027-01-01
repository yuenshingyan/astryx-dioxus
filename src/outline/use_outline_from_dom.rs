use dioxus::prelude::*;

use super::OutlineItem;

/// Build [`OutlineItem`]s from the existing ID and trimmed text of each h1–h6
/// descendant of the mounted article, in document order. Headings without an
/// ID or nonblank text are skipped; the hook does not modify the article.
///
/// Populate `container_ref` from the article's `onmounted` event. Clear it when
/// the article is removed if the hook's caller stays mounted. The list is empty
/// while the ref is `None` and in renderers without a browser DOM.
///
/// Use this for non-Markdown articles. For Markdown source, use a parser-aware
/// outline that shares the Markdown renderer's heading ID rules instead.
pub fn use_outline_from_dom(container_ref: ReadSignal<Option<MountedEvent>>) -> Vec<OutlineItem> {
    #[cfg(target_arch = "wasm32")]
    {
        browser::use_article_headings(container_ref)
    }

    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = container_ref;
        Vec::new()
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::prelude::*;
    use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
    use web_sys::Element as DomElement;
    use web_sys::js_sys::{Array, Function, JsString, Object, Reflect};

    use super::OutlineItem;

    #[wasm_bindgen]
    extern "C" {
        type MutationObserver;

        #[wasm_bindgen(method, structural, catch)]
        fn observe(
            this: &MutationObserver,
            target: &DomElement,
            options: &Object,
        ) -> Result<(), JsValue>;

        #[wasm_bindgen(method, structural)]
        fn disconnect(this: &MutationObserver);

        #[wasm_bindgen(extends = DomElement, js_name = Element)]
        type HeadingElement;

        #[wasm_bindgen(method, getter, structural, js_name = textContent)]
        fn text_content(this: &HeadingElement) -> JsString;
    }

    struct Subscription {
        observer: MutationObserver,
        _collect: Closure<dyn Fn()>,
    }

    impl Subscription {
        fn new(root: &DomElement, collect: impl Fn() + 'static) -> Option<Self> {
            let view = root.owner_document()?.default_view()?;
            let constructor = Reflect::get(view.as_ref(), &"MutationObserver".into()).ok()?;
            if !constructor.is_function() {
                return None;
            }

            let options = Object::new();
            for key in ["subtree", "childList", "characterData", "attributes"] {
                Reflect::set(&options, &key.into(), &JsValue::TRUE).ok()?;
            }
            let attribute_filter = Array::of1(&"id".into());
            Reflect::set(
                &options,
                &"attributeFilter".into(),
                attribute_filter.as_ref(),
            )
            .ok()?;

            let collect = Closure::own_aborting(collect);
            let observer = Reflect::construct(
                constructor.unchecked_ref::<Function>(),
                &Array::of1(collect.as_js_value()),
            )
            .ok()?
            .unchecked_into();
            let subscription = Self {
                observer,
                _collect: collect,
            };
            subscription.observer.observe(root, &options).ok()?;
            Some(subscription)
        }
    }

    impl Drop for Subscription {
        fn drop(&mut self) {
            self.observer.disconnect();
        }
    }

    pub(super) fn use_article_headings(
        container_ref: ReadSignal<Option<MountedEvent>>,
    ) -> Vec<OutlineItem> {
        let mut items = use_signal(|| None::<(DomElement, Vec<OutlineItem>)>);
        let active = use_hook(|| Rc::new(RefCell::new(None::<Subscription>)));
        let cleanup = active.clone();
        use_drop(move || drop(cleanup.borrow_mut().take()));

        use_effect(use_reactive(&container_ref, move |container_ref| {
            let root = article_element(container_ref);
            drop(active.borrow_mut().take());
            let Some(root) = root else {
                items.set(None);
                return;
            };
            let key = root.clone();
            let collect = move || {
                let headings = collect_headings(&key);
                let is_unchanged = items
                    .peek()
                    .as_ref()
                    .is_some_and(|(article, previous)| article == &key && previous == &headings);
                if !is_unchanged {
                    let mut items = items;
                    items.set(Some((key.clone(), headings)));
                }
            };
            *active.borrow_mut() = Subscription::new(&root, collect.clone());
            // Detached documents may have no observer, but still have headings.
            collect();
        }));

        // Never expose entries from the previous article while the effect rebinds.
        let Some(root) = article_element(container_ref) else {
            return Vec::new();
        };
        items
            .read()
            .as_ref()
            .filter(|(article, _)| article == &root)
            .map_or_else(Vec::new, |(_, headings)| headings.clone())
    }

    fn article_element(container_ref: ReadSignal<Option<MountedEvent>>) -> Option<DomElement> {
        container_ref
            .read()
            .as_ref()?
            .data()
            .downcast::<DomElement>()
            .cloned()
    }

    fn collect_headings(root: &DomElement) -> Vec<OutlineItem> {
        let Ok(headings) = root.query_selector_all("h1,h2,h3,h4,h5,h6") else {
            return Vec::new();
        };
        (0..headings.length())
            .filter_map(|index| {
                // The selector returns elements even when they belong to another realm.
                let heading: HeadingElement = headings.item(index)?.unchecked_into();
                outline_item(&heading)
            })
            .collect()
    }

    fn outline_item(heading: &HeadingElement) -> Option<OutlineItem> {
        let id = heading.id();
        if id.is_empty() {
            return None;
        }
        let level = match heading.local_name().as_str() {
            "h1" => 1,
            "h2" => 2,
            "h3" => 3,
            "h4" => 4,
            "h5" => 5,
            "h6" => 6,
            _ => return None,
        };
        let label = String::from(heading.text_content().trim());
        (!label.is_empty()).then_some(OutlineItem { id, label, level })
    }
}
