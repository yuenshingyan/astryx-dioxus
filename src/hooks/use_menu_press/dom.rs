use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::{Element as DomElement, HtmlElement, PointerEvent as DomPointerEvent};

use super::{
    MenuPressElement, MenuPressPointerType, MenuPressRelease, UseMenuPress, UseMenuPressOptions,
};

#[wasm_bindgen(module = "/src/hooks/use_menu_press/menu_press.js")]
extern "C" {
    type MenuPressController;

    #[wasm_bindgen(constructor)]
    fn new() -> MenuPressController;

    #[wasm_bindgen(method)]
    fn configure(this: &MenuPressController, selector: &str, enabled: bool, delay: Option<u32>);

    #[wasm_bindgen(method, js_name = setCallbacks)]
    fn set_callbacks(
        this: &MenuPressController,
        open: &JsValue,
        highlight: &JsValue,
        activate: &JsValue,
        dismiss: &JsValue,
        scroller: &JsValue,
    );

    #[wasm_bindgen(method, js_name = setMenu)]
    fn set_menu(this: &MenuPressController, menu: &DomElement);

    #[wasm_bindgen(method, js_name = setTrigger)]
    fn set_trigger(this: &MenuPressController, trigger: &DomElement);

    #[wasm_bindgen(method, js_name = isTriggerClickFromPress)]
    fn is_trigger_click_from_press(this: &MenuPressController) -> bool;

    #[wasm_bindgen(method)]
    fn cancel(this: &MenuPressController);

    #[wasm_bindgen(method)]
    fn disconnect(this: &MenuPressController);

    #[wasm_bindgen(js_name = isMenuPressActivation)]
    pub(super) fn is_menu_press_activation() -> bool;
}

type Open = dyn Fn(String) -> bool;
type Highlight = dyn Fn(JsValue);
type Activate = dyn Fn(HtmlElement, DomPointerEvent);
type Dismiss = dyn Fn();
type Scroller = dyn Fn() -> JsValue;

struct Binding {
    dom: MenuPressController,
    options: Rc<RefCell<UseMenuPressOptions>>,
    open: Closure<Open>,
    highlight: Closure<Highlight>,
    activate: Closure<Activate>,
    dismiss: Closure<Dismiss>,
    scroller: Closure<Scroller>,
}

impl Binding {
    fn new(options: UseMenuPressOptions) -> Self {
        let options = Rc::new(RefCell::new(options));

        let current = options.clone();
        let open: Closure<Open> = Closure::own_assert_unwind_safe(move |kind: String| {
            let pointer = match kind.as_str() {
                "mouse" => MenuPressPointerType::Mouse,
                "touch" => MenuPressPointerType::Touch,
                "pen" => MenuPressPointerType::Pen,
                _ => return false,
            };
            let callback = current.borrow().on_trigger_press;
            callback.is_some_and(|callback| callback.call(pointer))
        });

        let current = options.clone();
        let highlight: Closure<Highlight> = Closure::own_assert_unwind_safe(move |row: JsValue| {
            let callback = current.borrow().on_highlight;
            if let Some(callback) = callback {
                let row = row
                    .dyn_into::<HtmlElement>()
                    .ok()
                    .map(MenuPressElement::from_element);
                callback.call(row);
            }
        });

        let current = options.clone();
        let activate: Closure<Activate> = Closure::own_assert_unwind_safe(move |row, event| {
            let callback = current.borrow().on_activate;
            if let Some(callback) = callback {
                callback.call((
                    MenuPressElement::from_element(row),
                    MenuPressRelease { event },
                ));
            }
        });

        let current = options.clone();
        let dismiss: Closure<Dismiss> = Closure::own_assert_unwind_safe(move || {
            let callback = current.borrow().on_dismiss;
            if let Some(callback) = callback {
                callback.call(());
            }
        });

        let current = options.clone();
        let scroller: Closure<Scroller> = Closure::own_assert_unwind_safe(move || {
            let callback = current.borrow().get_scroller;
            callback
                .and_then(|callback| callback.call(()))
                .map_or(JsValue::NULL, |scroller| scroller.element.into())
        });

        let binding = Self {
            dom: MenuPressController::new(),
            options,
            open,
            highlight,
            activate,
            dismiss,
            scroller,
        };
        binding.configure();
        binding
    }

    fn configure(&self) {
        let undefined = JsValue::UNDEFINED;
        let options = self.options.borrow();
        self.dom.configure(
            options.item_selector.trim(),
            options.is_enabled,
            options.long_press_delay_ms,
        );
        self.dom.set_callbacks(
            options
                .on_trigger_press
                .map_or(&undefined, |_| self.open.as_ref()),
            options
                .on_highlight
                .map_or(&undefined, |_| self.highlight.as_ref()),
            options
                .on_activate
                .map_or(&undefined, |_| self.activate.as_ref()),
            options
                .on_dismiss
                .map_or(&undefined, |_| self.dismiss.as_ref()),
            options
                .get_scroller
                .map_or(&undefined, |_| self.scroller.as_ref()),
        );
    }
}

#[derive(Clone)]
pub(super) struct Controller(Rc<Binding>);

impl Controller {
    pub(super) fn is_trigger_click_from_press(&self) -> bool {
        self.0.dom.is_trigger_click_from_press()
    }

    pub(super) fn cancel(&self) {
        self.0.dom.cancel();
    }
}

pub(super) fn use_controller(options: UseMenuPressOptions) -> UseMenuPress {
    let controller = use_hook(|| Controller(Rc::new(Binding::new(options.clone()))));
    let configured = controller.clone();
    use_effect(use_reactive(&options, move |options| {
        *configured.0.options.borrow_mut() = options;
        configured.0.configure();
    }));

    let cleanup = controller.clone();
    use_drop(move || cleanup.0.dom.disconnect());

    let menu = controller.clone();
    let menu_ref = use_callback(move |event: MountedEvent| {
        if let Some(element) = event.data().downcast::<DomElement>() {
            menu.0.dom.set_menu(element);
        }
    });
    let trigger = controller.clone();
    let trigger_ref = use_callback(move |event: MountedEvent| {
        if let Some(element) = event.data().downcast::<DomElement>() {
            trigger.0.dom.set_trigger(element);
        }
    });

    UseMenuPress {
        menu_ref,
        trigger_ref,
        controller,
    }
}
