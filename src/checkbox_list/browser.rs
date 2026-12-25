use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element, Event, FocusOptions, HtmlInputElement, MediaQueryList, MouseEvent};

use super::required_group::{OPTION, OPTION_CHANGE};
use crate::hooks::use_clickable_container::INTERACTIVE_SELECTORS;
use crate::hooks::use_press_feedback::{PressFeedbackConfig, PressRegistration};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

const DELEGATES: &str = "data-astryx-checkbox-delegates";
const CONTAINER: &str = "data-astryx-container-press";
const ACTION: &str = "data-astryx-container-action";

#[wasm_bindgen]
extern "C" {
    type MutationObserver;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);
}

pub(super) fn use_item_controller(id: String) -> EventHandler<MountedEvent> {
    let controller = use_hook(|| Rc::new(RefCell::new(None::<ItemRegistration>)));
    let cleanup = controller.clone();
    use_drop(move || drop(cleanup.borrow_mut().take()));
    EventHandler::new(move |event: MountedEvent| {
        drop(controller.borrow_mut().take());
        if let Some(input) = event
            .data()
            .downcast::<Element>()
            .and_then(|node| node.dyn_ref::<HtmlInputElement>())
        {
            *controller.borrow_mut() = ItemRegistration::new(input, id.clone());
        }
    })
}

struct ItemRegistration {
    state: Rc<Item>,
    observer: MutationObserver,
    _mutations: Closure<dyn Fn(Array)>,
    _listeners: [InputSubscription; 2],
}

struct Item {
    input: HtmlInputElement,
    row: Element,
    coarse: MediaQueryList,
    nested_control: String,
    id: String,
    press: RefCell<Option<PressRegistration>>,
}

impl ItemRegistration {
    fn new(input: &HtmlInputElement, id: String) -> Option<Self> {
        let row = input.closest(".astryx-checkbox-list-item").ok()??;
        let view = row.owner_document()?.default_view()?;
        let coarse = view.match_media("(pointer: coarse)").ok()??;
        let state = Rc::new(Item {
            input: input.clone(),
            row,
            coarse,
            id,
            press: RefCell::default(),
            nested_control: format!(
                "{INTERACTIVE_SELECTORS},summary,label,[contenteditable]:not([contenteditable=false]),[tabindex],.astryx-checkbox-list-item"
            ),
        });
        let click = listen_input(
            &state.row,
            "click",
            {
                let state = Rc::downgrade(&state);
                move |event| {
                    if let Some(state) = state.upgrade()
                        && let Some(event) = event.dyn_ref::<MouseEvent>()
                    {
                        state.delegate(event);
                    }
                    Ok(())
                }
            },
            InputListenerOptions::default(),
        )
        .ok()?;
        let media = listen_input(
            &state.coarse,
            "change",
            {
                let state = Rc::downgrade(&state);
                move |_| {
                    if let Some(state) = state.upgrade() {
                        state.sync_press();
                    }
                    Ok(())
                }
            },
            InputListenerOptions::default(),
        )
        .ok()?;
        let mutations = Closure::<dyn Fn(Array)>::own_aborting({
            let state = Rc::downgrade(&state);
            move |records: Array| {
                let Some(state) = state.upgrade() else {
                    return;
                };
                let is_target = |record: &JsValue, element: &Element| {
                    Reflect::get(record, &"target".into())
                        .is_ok_and(|target| Object::is(&target, element.as_ref()))
                };
                if records.iter().any(|record| is_target(&record, &state.row)) {
                    state.sync_press();
                }
                if state.row.has_attribute(OPTION)
                    && records
                        .iter()
                        .any(|record| is_target(&record, &state.input))
                {
                    state.option_changed();
                }
            }
        });
        let constructor: Function = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let observer: MutationObserver =
            Reflect::construct(&constructor, &Array::of1(mutations.as_js_value()))
                .ok()?
                .unchecked_into();
        let registration = Self {
            state,
            observer,
            _mutations: mutations,
            _listeners: [click, media],
        };
        registration.observe(&registration.state.row, &[DELEGATES])?;
        registration.observe(
            input,
            &["data-checked", "aria-disabled", "readonly", "disabled"],
        )?;
        registration.state.sync_press();
        Some(registration)
    }

    fn observe(&self, target: &Element, attributes: &[&str]) -> Option<()> {
        let options = Object::new();
        let filter: Array = attributes
            .iter()
            .map(|name| JsValue::from_str(name))
            .collect();
        Reflect::set(&options, &"attributes".into(), &JsValue::TRUE).ok()?;
        Reflect::set(&options, &"attributeFilter".into(), &filter).ok()?;
        self.observer.observe(target, &options).ok()
    }
}

impl Drop for ItemRegistration {
    fn drop(&mut self) {
        self.observer.disconnect();
        self.state.detach_press();
    }
}

impl Item {
    fn can_delegate(&self) -> bool {
        self.row.get_attribute(DELEGATES).as_deref() == Some("true")
    }

    fn delegate(&self, event: &MouseEvent) {
        if !self.can_delegate() || event.default_prevented() || event.button() != 0 {
            return;
        }
        if let Some(selection) = self
            .row
            .owner_document()
            .and_then(|document| document.get_selection().ok().flatten())
            && !selection.is_collapsed()
            && self.row.contains(selection.anchor_node().as_ref())
        {
            return;
        }
        for node in event.composed_path().iter() {
            if Object::is(&node, self.row.as_ref()) {
                break;
            }
            if node
                .dyn_ref::<Element>()
                .is_some_and(|node| node.matches(&self.nested_control).unwrap_or(false))
            {
                return;
            }
        }
        event.stop_propagation();
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        let _ = self.input.focus_with_options(&options);
        self.input.click();
    }

    fn detach_press(&self) {
        drop(self.press.borrow_mut().take());
        let _ = self.row.remove_attribute(CONTAINER);
        let _ = self.input.remove_attribute(ACTION);
    }

    fn sync_press(&self) {
        if !self.coarse.matches() || !self.can_delegate() {
            self.detach_press();
        } else if self.press.borrow().is_none() {
            let _ = self.row.set_attribute(CONTAINER, "true");
            let _ = self.input.set_attribute(ACTION, "");
            *self.press.borrow_mut() = PressRegistration::attach(
                &self.row,
                PressFeedbackConfig {
                    id: self.id.clone(),
                    label: String::new(),
                    tooltip: None,
                    is_icon_only: false,
                    is_loading: false,
                    is_disabled: false,
                },
                None,
                false,
            );
        }
    }

    fn option_changed(&self) {
        let Some(view) = self
            .input
            .owner_document()
            .and_then(|document| document.default_view())
        else {
            return;
        };
        let Some(constructor) = Reflect::get(view.as_ref(), &"Event".into())
            .ok()
            .and_then(|value| value.dyn_into::<Function>().ok())
        else {
            return;
        };
        let options = Object::new();
        let _ = Reflect::set(&options, &"bubbles".into(), &JsValue::TRUE);
        if let Ok(event) = Reflect::construct(
            &constructor,
            &Array::of2(&OPTION_CHANGE.into(), options.as_ref()),
        ) {
            let _ = self.input.dispatch_event(event.unchecked_ref::<Event>());
        }
    }
}
