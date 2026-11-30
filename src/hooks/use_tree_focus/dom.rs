use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::queue_effect;
use dioxus::prelude::*;
use wasm_bindgen::{JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::{Element as DomElement, HtmlElement, KeyboardEvent as DomKeyEvent};

use super::{TreeFocusItem, UseTreeFocus, UseTreeFocusOptions};

const TYPEAHEAD_SOURCE: &str = concat!(
    include_str!("../../utils/typeahead_match.js"),
    include_str!("../use_tree_focus.js"),
);

#[wasm_bindgen(module = "/src/hooks/use_tree_focus/dom.js")]
extern "C" {
    type TreeFocusController;

    #[wasm_bindgen(js_name = createTreeFocus)]
    fn create_tree_focus(root: &DomElement, typeahead_source: &str) -> TreeFocusController;
    #[wasm_bindgen(method, js_name = setCallbacks)]
    fn set_callbacks(
        this: &TreeFocusController,
        is_disabled: &JsValue,
        get_level: &JsValue,
        on_toggle_expand: &JsValue,
        on_activate: &JsValue,
        on_active_change: &JsValue,
    );
    #[wasm_bindgen(method)]
    fn configure(this: &TreeFocusController, selector: &str, has_roving: bool, has_typeahead: bool);
    #[wasm_bindgen(method)]
    fn disconnect(this: &TreeFocusController);
    #[wasm_bindgen(method, js_name = handleKeyDown)]
    fn handle_key_down(this: &TreeFocusController, event: &DomKeyEvent) -> bool;
    #[wasm_bindgen(method, js_name = handleFocus)]
    fn handle_focus(this: &TreeFocusController);
    #[wasm_bindgen(method, js_name = focusFirst)]
    fn focus_first(this: &TreeFocusController) -> bool;
    #[wasm_bindgen(method, js_name = focusLast)]
    fn focus_last(this: &TreeFocusController) -> bool;
}

fn clear(binding: &RefCell<Option<Rc<TreeFocusController>>>) {
    let old = binding.borrow_mut().take();
    if let Some(old) = old {
        old.disconnect();
    }
}

pub(super) fn use_controller(options: UseTreeFocusOptions) -> UseTreeFocus {
    let mounted = use_hook(|| Rc::new(RefCell::new(None::<Rc<TreeFocusController>>)));
    let config = (
        options.item_selector,
        options.has_roving_tab_index,
        options.typeahead,
    );
    let is_disabled = use_callback(move |element| {
        options
            .is_item_disabled
            .map(|callback| callback.call(TreeFocusItem { element }))
    });
    let get_level = use_callback(move |element| {
        options
            .get_level
            .map(|callback| callback.call(TreeFocusItem { element }))
    });
    let on_toggle = use_callback(move |id| {
        if let Some(callback) = options.on_toggle_expand {
            callback.call(id);
        }
    });
    let on_activate = use_callback(move |(element, id)| {
        options
            .on_activate
            .and_then(|callback| callback.call((TreeFocusItem { element }, id)))
    });
    let on_active = use_callback(move |id| {
        if let Some(callback) = options.on_active_change {
            callback.call(id);
        }
    });
    // Keep the browser callbacks alive through observer delivery; `use_callback`
    // supplies the current options after a rerender without remounting the tree.
    let bridges = use_hook(|| {
        Rc::new((
            Closure::<dyn Fn(HtmlElement) -> Option<bool>>::new(move |item| is_disabled.call(item)),
            Closure::<dyn Fn(HtmlElement) -> Option<u32>>::new(move |item| get_level.call(item)),
            Closure::<dyn Fn(String)>::new(move |id| on_toggle.call(id)),
            Closure::<dyn Fn(HtmlElement, Option<String>) -> Option<bool>>::new(move |item, id| {
                on_activate.call((item, id))
            }),
            Closure::<dyn Fn(Option<String>)>::new(move |id| on_active.call(id)),
        ))
    });

    let binding = mounted.clone();
    let mount_config = config.clone();
    let tree_ref = use_callback(move |event: MountedEvent| {
        let data = event.data();
        let Some(root) = data.downcast::<DomElement>() else {
            return;
        };
        clear(&binding);
        let controller = Rc::new(create_tree_focus(root, TYPEAHEAD_SOURCE));
        let (disabled, level, toggle, activate, active) = bridges.as_ref();
        controller.set_callbacks(
            disabled.as_ref(),
            level.as_ref(),
            toggle.as_ref(),
            activate.as_ref(),
            active.as_ref(),
        );
        controller.configure(&mount_config.0, mount_config.1, mount_config.2);
        *binding.borrow_mut() = Some(controller);
    });

    let configured = mounted.clone();
    // A custom disabled predicate can change without any DOM attribute changing.
    queue_effect(move || {
        let dom = configured.borrow().clone();
        if let Some(dom) = dom {
            dom.configure(&config.0, config.1, config.2);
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
            event.prevent_default();
        }
    });

    let focus = mounted.clone();
    let handle_focus = use_callback(move |_| {
        let dom = focus.borrow().clone();
        if let Some(dom) = dom {
            dom.handle_focus();
        }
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
    UseTreeFocus {
        tree_ref,
        handle_key_down,
        handle_focus,
        focus_first,
        focus_last,
    }
}
