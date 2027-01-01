use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element as DomElement, Event, FocusOptions, HtmlInputElement, MouseEvent, Window};

use crate::hooks::use_clickable_container::INTERACTIVE_SELECTORS;
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

const CONTROLLED_RADIO: &str = "input[type=radio][data-radio-checked]";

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
}

pub(super) fn use_group() -> EventHandler<MountedEvent> {
    use_registration(Group::attach)
}

pub(super) fn use_row() -> EventHandler<MountedEvent> {
    use_registration(delegate_row)
}

fn use_registration<T: 'static>(
    attach: fn(&DomElement) -> Option<T>,
) -> EventHandler<MountedEvent> {
    let registration = use_hook(|| Rc::new(RefCell::new(None)));
    let cleanup = registration.clone();
    use_drop(move || drop(cleanup.take()));
    EventHandler::new(move |event: MountedEvent| {
        drop(registration.take());
        if let Some(element) = event.data().downcast::<DomElement>() {
            registration.replace(attach(element));
        }
    })
}

struct Group {
    listeners: Vec<InputSubscription>,
    observer: MutationObserver,
    _mutations: Closure<dyn Fn()>,
    _state: Rc<Checkedness>,
}

impl Group {
    fn attach(root: &DomElement) -> Option<Self> {
        let state = Checkedness::new(root.clone())?;
        let weak = Rc::downgrade(&state);
        let mutations = Closure::<dyn Fn()>::own_aborting(move || {
            if let Some(state) = weak.upgrade() {
                state.sync();
            }
        });
        let constructor: Function = Reflect::get(state.view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let observer = Reflect::construct(&constructor, &Array::of1(mutations.as_js_value()))
            .ok()?
            .unchecked_into();
        let mut group = Self {
            listeners: Vec::new(),
            observer,
            _mutations: mutations,
            _state: state.clone(),
        };
        let options = Object::new();
        for name in ["subtree", "childList", "attributes"] {
            Reflect::set(&options, &name.into(), &JsValue::TRUE).ok()?;
        }
        Reflect::set(
            &options,
            &"attributeFilter".into(),
            &Array::of1(&"data-radio-checked".into()),
        )
        .ok()?;
        group.observer.observe(root, &options).ok()?;
        let capture = InputListenerOptions {
            is_capture: true,
            ..Default::default()
        };
        for kind in ["click", "change"] {
            let weak = Rc::downgrade(&state);
            group.listeners.push(
                listen_input(
                    root,
                    kind,
                    move |event| {
                        if let Some(state) = weak.upgrade()
                            && let Some(radio) = state.target(&event)
                        {
                            let is_focusable_disabled =
                                radio.get_attribute("aria-disabled").as_deref() == Some("true");
                            match (kind, is_focusable_disabled) {
                                ("click", true) => event.prevent_default(),
                                ("change", true) => state.sync(),
                                ("change", false) => state.schedule(),
                                _ => (),
                            }
                        }
                        Ok(())
                    },
                    capture,
                )
                .ok()?,
            );
        }
        if let Some(form) = root.closest("form").ok()? {
            let weak = Rc::downgrade(&state);
            let expected = form.clone();
            group.listeners.push(
                listen_input(
                    &form,
                    "reset",
                    move |event| {
                        if event.target().as_ref() == Some(expected.as_ref())
                            && let Some(state) = weak.upgrade()
                        {
                            state.schedule();
                        }
                        Ok(())
                    },
                    capture,
                )
                .ok()?,
            );
        }
        state.sync();
        Some(group)
    }
}

impl Drop for Group {
    fn drop(&mut self) {
        self.listeners.clear();
        self.observer.disconnect();
    }
}

struct Checkedness {
    root: DomElement,
    view: Window,
    pending: Cell<Option<i32>>,
    restore: Closure<dyn Fn()>,
}

impl Checkedness {
    fn new(root: DomElement) -> Option<Rc<Self>> {
        let view = root.owner_document()?.default_view()?;
        Some(Rc::new_cyclic(|weak: &std::rc::Weak<Self>| {
            let weak = weak.clone();
            Self {
                root,
                view,
                pending: Cell::new(None),
                restore: Closure::own_aborting(move || {
                    if let Some(state) = weak.upgrade() {
                        state.pending.set(None);
                        state.sync();
                    }
                }),
            }
        }))
    }

    fn owns(&self, radio: &HtmlInputElement) -> bool {
        radio.closest("[role=radiogroup]").ok().flatten().as_ref() == Some(&self.root)
    }

    fn target(&self, event: &Event) -> Option<HtmlInputElement> {
        let input = event.target()?.dyn_into::<HtmlInputElement>().ok()?;
        (input.matches(CONTROLLED_RADIO).unwrap_or(false) && self.owns(&input)).then_some(input)
    }

    fn sync(&self) {
        let Ok(radios) = self.root.query_selector_all(CONTROLLED_RADIO) else {
            return;
        };
        for index in 0..radios.length() {
            if let Some(radio) = radios
                .item(index)
                .and_then(|node| node.dyn_into::<HtmlInputElement>().ok())
                && self.owns(&radio)
            {
                let is_checked =
                    radio.get_attribute("data-radio-checked").as_deref() == Some("true");
                if radio.checked() != is_checked {
                    radio.set_checked(is_checked);
                }
            }
        }
    }

    fn schedule(&self) {
        // Native reset/change must finish before restoring the controlled value.
        self.clear();
        self.pending.set(
            self.view
                .set_timeout_with_callback_and_timeout_and_arguments_0(
                    self.restore.as_js_value().unchecked_ref(),
                    0,
                )
                .ok(),
        );
    }

    fn clear(&self) {
        if let Some(timer) = self.pending.take() {
            self.view.clear_timeout_with_handle(timer);
        }
    }
}

impl Drop for Checkedness {
    fn drop(&mut self) {
        self.clear();
    }
}

fn delegate_row(element: &DomElement) -> Option<InputSubscription> {
    let radio = element.dyn_ref::<HtmlInputElement>()?.clone();
    let row = radio.closest(".astryx-radio-list-item").ok()??;
    let boundary = row.clone();
    let nested_control = format!(
        "{INTERACTIVE_SELECTORS},summary,label,[contenteditable]:not([contenteditable=\"false\"]),[tabindex]"
    );
    listen_input(
        &row,
        "click",
        move |event| {
            let Some(click) = event.dyn_ref::<MouseEvent>() else {
                return Ok(());
            };
            if radio.disabled()
                || radio.get_attribute("aria-disabled").as_deref() == Some("true")
                || click.default_prevented()
                || click.button() != 0
            {
                return Ok(());
            }
            if let Some(selection) = boundary
                .owner_document()
                .and_then(|document| document.get_selection().ok().flatten())
                && !selection.is_collapsed()
                && boundary.contains(selection.anchor_node().as_ref())
            {
                return Ok(());
            }
            for node in click.composed_path().iter() {
                if Object::is(&node, boundary.as_ref()) {
                    break;
                }
                if node
                    .dyn_ref::<DomElement>()
                    .is_some_and(|node| node.matches(&nested_control).unwrap_or(false))
                {
                    return Ok(());
                }
            }
            click.stop_propagation();
            let options = FocusOptions::new();
            options.set_prevent_scroll(true);
            let _ = radio.focus_with_options(&options);
            radio.click();
            Ok(())
        },
        InputListenerOptions::default(),
    )
    .ok()
}
