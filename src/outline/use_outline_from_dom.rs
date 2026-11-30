use dioxus::prelude::*;

use super::OutlineItem;

/// Build [`OutlineItem`]s from the existing ID and trimmed text of each h1–h6
/// descendant of the mounted article, in document order.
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
    use web_sys::{Element as DomElement, js_sys::Array};

    use super::OutlineItem;

    #[wasm_bindgen(module = "/src/outline/use_outline_from_dom.js")]
    extern "C" {
        type ArticleObserver;

        #[wasm_bindgen(constructor)]
        fn new(root: &DomElement, report: &Closure<dyn FnMut(Array)>) -> ArticleObserver;
        #[wasm_bindgen(method)]
        fn disconnect(this: &ArticleObserver);
    }

    struct Subscription {
        observer: ArticleObserver,
        _report: Closure<dyn FnMut(Array)>,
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
            let report = Closure::<dyn FnMut(Array)>::new(move |rows: Array| {
                let headings: Vec<_> = rows.iter().filter_map(outline_item).collect();
                let is_unchanged = items
                    .peek()
                    .as_ref()
                    .is_some_and(|(article, previous)| article == &key && previous == &headings);
                if !is_unchanged {
                    items.set(Some((key.clone(), headings)));
                }
            });
            let observer = ArticleObserver::new(&root, &report);
            *active.borrow_mut() = Some(Subscription {
                observer,
                _report: report,
            });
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

    fn outline_item(row: JsValue) -> Option<OutlineItem> {
        let row = row.dyn_into::<Array>().ok()?;
        let id = row.get(0).as_string()?;
        let label = row.get(1).as_string()?;
        let depth = row.get(2).as_f64()?;
        let level = (1..=6).find(|&level| f64::from(level) == depth)?;
        Some(OutlineItem { id, label, level })
    }
}
