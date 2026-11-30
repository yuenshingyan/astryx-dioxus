use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
use web_sys::{Element as DomElement, HtmlElement, KeyboardEvent as DomKeyEvent};

use super::{ListFocusItem, ListFocusOrientation, UseListFocus, UseListFocusOptions};

#[wasm_bindgen(module = "/src/hooks/list_focus_dom.js")]
extern "C" {
    pub(super) type ListFocusController;

    #[wasm_bindgen(constructor)]
    fn new(root: &DomElement) -> ListFocusController;

    #[wasm_bindgen(method, js_name = setNavigation)]
    fn set_navigation(
        this: &ListFocusController,
        orientation: &str,
        wrap: bool,
        has_home_end: bool,
        has_paging: bool,
        has_caret_guard: bool,
    );
    #[wasm_bindgen(method, js_name = setItems)]
    fn set_items(
        this: &ListFocusController,
        selector: &str,
        boundary: Option<String>,
        has_roving: bool,
    );
    #[wasm_bindgen(method)]
    fn disconnect(this: &ListFocusController);
    #[wasm_bindgen(method, js_name = handleKeyDown)]
    fn handle_key_down(this: &ListFocusController, event: &DomKeyEvent, has_escape: bool) -> bool;
    #[wasm_bindgen(method, js_name = handleFocus)]
    fn handle_focus(this: &ListFocusController);
    #[wasm_bindgen(method, js_name = ownsEvent)]
    fn owns_event(this: &ListFocusController, event: &DomKeyEvent) -> bool;
    #[wasm_bindgen(method, js_name = focusItem)]
    pub(super) fn focus_item(this: &ListFocusController, index: i32);
    #[wasm_bindgen(method, js_name = focusFirst)]
    pub(super) fn focus_first(this: &ListFocusController) -> bool;
    #[wasm_bindgen(method, js_name = focusLast)]
    pub(super) fn focus_last(this: &ListFocusController) -> bool;
    #[wasm_bindgen(method, js_name = getItems)]
    fn get_items(this: &ListFocusController) -> Vec<JsValue>;
}

impl ListFocusController {
    fn update(&self, options: &UseListFocusOptions) {
        let orientation = match options.orientation {
            ListFocusOrientation::Horizontal => "horizontal",
            ListFocusOrientation::Vertical => "vertical",
            ListFocusOrientation::Both => "both",
        };
        self.set_navigation(
            orientation,
            options.wrap,
            options.has_home_end,
            options.has_paging,
            options.has_caret_guard,
        );
        self.set_items(
            &options.item_selector,
            options.boundary_selector.clone(),
            options.has_roving_tab_index,
        );
    }
}

struct ControllerState {
    dom: Option<Rc<ListFocusController>>,
    has_boundary: bool,
}

#[derive(Clone)]
pub(super) struct Controller(Rc<RefCell<ControllerState>>);

impl Controller {
    pub(super) fn current(&self) -> Option<Rc<ListFocusController>> {
        self.0.borrow().dom.clone()
    }

    fn clear(&self) {
        let dom = self.0.borrow_mut().dom.take();
        if let Some(dom) = dom {
            dom.disconnect();
        }
    }

    pub(super) fn owns_event(&self, event: &KeyboardEvent) -> bool {
        if !self.0.borrow().has_boundary {
            return true;
        }
        self.current().is_some_and(|dom| {
            event
                .data()
                .downcast::<DomKeyEvent>()
                .is_some_and(|event| dom.owns_event(event))
        })
    }

    pub(super) fn get_items(&self) -> Vec<ListFocusItem> {
        self.current().map_or_else(Vec::new, |dom| {
            dom.get_items()
                .into_iter()
                .filter_map(|item| item.dyn_into::<HtmlElement>().ok())
                .map(|element| ListFocusItem { element })
                .collect()
        })
    }
}

pub(super) fn use_controller(options: UseListFocusOptions) -> UseListFocus {
    let controller = use_hook(|| {
        Controller(Rc::new(RefCell::new(ControllerState {
            dom: None,
            has_boundary: options.boundary_selector.is_some(),
        })))
    });

    let cleanup = controller.clone();
    use_drop(move || cleanup.clear());

    let mounted = controller.clone();
    let mount_options = options.clone();
    let list_ref = use_callback(move |event: MountedEvent| {
        if let Some(root) = event.data().downcast::<DomElement>() {
            mounted.clear();
            let dom = Rc::new(ListFocusController::new(root));
            dom.update(&mount_options);
            *mounted.0.borrow_mut() = ControllerState {
                dom: Some(dom),
                has_boundary: mount_options.boundary_selector.is_some(),
            };
        }
    });

    let configured = controller.clone();
    use_effect(use_reactive(&options, move |options| {
        configured.0.borrow_mut().has_boundary = options.boundary_selector.is_some();
        if let Some(dom) = configured.current() {
            dom.update(&options);
        }
    }));

    let keyboard = controller.clone();
    let handle_key_down = use_callback(move |event: KeyboardEvent| {
        if !event.default_action_enabled() {
            return;
        }
        let Some(dom) = keyboard.current() else {
            return;
        };
        let data = event.data();
        let Some(native) = data.downcast::<DomKeyEvent>() else {
            return;
        };
        if dom.handle_key_down(native, options.on_escape.is_some()) {
            event.prevent_default();
            if native.key() == "Escape"
                && let Some(callback) = options.on_escape
            {
                callback.call(());
            }
        }
    });

    let focus = controller.clone();
    let handle_focus = use_callback(move |_| {
        if let Some(dom) = focus.current() {
            dom.handle_focus();
        }
    });

    UseListFocus {
        list_ref,
        handle_key_down,
        handle_focus,
        controller,
    }
}
