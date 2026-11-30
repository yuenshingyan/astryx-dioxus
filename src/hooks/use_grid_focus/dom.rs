use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::queue_effect;
use dioxus::prelude::*;
use wasm_bindgen::{JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::{Element as DomElement, HtmlElement, KeyboardEvent as DomKeyEvent};

use super::{GridFocusElement, GridFocusNavigation, UseGridFocus, UseGridFocusOptions};

#[wasm_bindgen(module = "/src/hooks/use_grid_focus/dom.js")]
extern "C" {
    type GridFocusController;

    #[wasm_bindgen(constructor)]
    fn new(
        root: &DomElement,
        is_focusable: &JsValue,
        resolve_target: &JsValue,
        on_boundary: &JsValue,
    ) -> GridFocusController;
    #[wasm_bindgen(method)]
    fn configure(this: &GridFocusController, columns: usize, selector: &str, has_roving: bool);
    #[wasm_bindgen(method)]
    fn disconnect(this: &GridFocusController);
    #[wasm_bindgen(method, js_name = handleKeyDown)]
    fn handle_key_down(this: &GridFocusController, event: &DomKeyEvent) -> bool;
    #[wasm_bindgen(method, js_name = handleFocus)]
    fn handle_focus(this: &GridFocusController);
    #[wasm_bindgen(method, js_name = focusCell)]
    fn focus_cell(this: &GridFocusController, index: i32) -> bool;
    #[wasm_bindgen(method, js_name = focusFirst)]
    fn focus_first(this: &GridFocusController) -> bool;
    #[wasm_bindgen(method, js_name = focusLast)]
    fn focus_last(this: &GridFocusController) -> bool;
}

fn clear(binding: &RefCell<Option<Rc<GridFocusController>>>) {
    let old = binding.borrow_mut().take();
    if let Some(old) = old {
        old.disconnect();
    }
}

pub(super) fn use_controller(options: UseGridFocusOptions) -> UseGridFocus {
    let mounted = use_hook(|| Rc::new(RefCell::new(None::<Rc<GridFocusController>>)));
    let config = (
        options.columns,
        options.cell_selector,
        options.has_roving_tab_index,
    );
    let is_focusable = use_callback(move |element| {
        options
            .is_cell_focusable
            .is_none_or(|check| check.call(GridFocusElement { element }))
    });
    let resolve_target = use_callback(move |element: HtmlElement| match options.get_focus_target {
        None => Some(element),
        Some(resolve) => resolve
            .call(GridFocusElement { element })
            .map(|target| target.element),
    });
    let on_boundary = use_callback(move |(is_before, column, offset)| {
        let callback = if is_before {
            options.on_navigate_before
        } else {
            options.on_navigate_after
        };
        if let Some(callback) = callback {
            callback.call(GridFocusNavigation { column, offset });
        }
    });
    // Stable JS callbacks outlive observer deliveries, but read the latest Rust options.
    let bridges = use_hook(|| {
        Rc::new((
            Closure::<dyn Fn(HtmlElement) -> bool>::new(move |element| is_focusable.call(element)),
            Closure::<dyn Fn(HtmlElement) -> Option<HtmlElement>>::new(move |element| {
                resolve_target.call(element)
            }),
            Closure::<dyn Fn(bool, usize, usize)>::new(move |is_before, column, offset| {
                on_boundary.call((is_before, column, offset));
            }),
        ))
    });

    let binding = mounted.clone();
    let mount_config = config.clone();
    let grid_ref = use_callback(move |event: MountedEvent| {
        let data = event.data();
        let Some(root) = data.downcast::<DomElement>() else {
            return;
        };
        clear(&binding);
        let (filter, resolve, boundary) = bridges.as_ref();
        let controller = Rc::new(GridFocusController::new(
            root,
            filter.as_ref(),
            resolve.as_ref(),
            boundary.as_ref(),
        ));
        controller.configure(mount_config.0, &mount_config.1, mount_config.2);
        *binding.borrow_mut() = Some(controller);
    });

    let configured = mounted.clone();
    // A caller's predicate can change after a render without a DOM mutation.
    queue_effect(move || {
        let dom = configured.borrow().clone();
        if let Some(dom) = dom {
            dom.configure(config.0, &config.1, config.2);
        }
    });
    let cleanup = mounted.clone();
    use_drop(move || clear(&cleanup));

    let keyboard = mounted.clone();
    let handle_key_down = use_callback(move |event: KeyboardEvent| {
        if !event.default_action_enabled() {
            return;
        }
        let dom = keyboard.borrow().clone();
        let data = event.data();
        if let (Some(dom), Some(native)) = (dom, data.downcast::<DomKeyEvent>())
            && dom.handle_key_down(native)
        {
            let page_callback = match event.key() {
                Key::PageUp => options.on_page_up,
                Key::PageDown => options.on_page_down,
                _ => None,
            };
            event.prevent_default();
            event.stop_propagation();
            if let Some(callback) = page_callback {
                callback.call(event);
            }
        }
    });

    let focus = mounted.clone();
    let handle_focus = use_callback(move |_| {
        let dom = focus.borrow().clone();
        if let Some(dom) = dom {
            dom.handle_focus();
        }
    });
    let indexed = mounted.clone();
    let focus_cell = use_callback(move |index| {
        let dom = indexed.borrow().clone();
        dom.is_some_and(|dom| dom.focus_cell(index))
    });
    let first = mounted.clone();
    let focus_first = use_callback(move |()| {
        let dom = first.borrow().clone();
        dom.is_some_and(|dom| dom.focus_first())
    });
    let focus_last = use_callback(move |()| {
        let dom = mounted.borrow().clone();
        dom.is_some_and(|dom| dom.focus_last())
    });
    UseGridFocus {
        grid_ref,
        handle_key_down,
        handle_focus,
        focus_cell,
        focus_first,
        focus_last,
    }
}
