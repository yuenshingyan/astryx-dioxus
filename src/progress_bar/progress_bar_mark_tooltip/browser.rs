use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element as DomElement, EventTarget, FocusOptions, HtmlElement, Node, Window};

use crate::hooks::use_press_feedback::{PressFeedbackConfig, PressRegistration};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

#[wasm_bindgen]
extern "C" {
    type MutationObserver;
    #[wasm_bindgen(constructor, catch)]
    fn new(callback: &Function) -> Result<MutationObserver, JsValue>;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Node, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);
    #[wasm_bindgen(method, structural, js_name = takeRecords)]
    fn take_records(this: &MutationObserver) -> Array;
}

pub(super) fn use_mark(id: String, label: String) -> EventHandler<MountedEvent> {
    let binding = use_hook(|| Rc::new(RefCell::new(None::<MarkBinding>)));
    let cleanup = binding.clone();
    use_drop(move || drop(cleanup.take()));
    let config = PressFeedbackConfig {
        id,
        tooltip: Some(label.clone()),
        label,
        is_icon_only: false,
        is_loading: false,
        is_disabled: false,
    };
    let update = binding.clone();
    use_effect(use_reactive(&config, move |config| {
        if let Some(binding) = update.borrow().as_ref() {
            binding.press.update(config);
        }
    }));
    EventHandler::new(move |event: MountedEvent| {
        drop(binding.take());
        if let Some(root) = event.data().downcast::<DomElement>() {
            binding.replace(MarkBinding::attach(root, config.clone()));
        }
    })
}

struct MarkBinding {
    press: Rc<PressRegistration>,
    _click: Option<InputSubscription>,
    _focus: Option<FocusRetention>,
}

impl MarkBinding {
    fn attach(root: &DomElement, config: PressFeedbackConfig) -> Option<Self> {
        let press = Rc::new(PressRegistration::attach(root, config, None, true)?);
        let weak = Rc::downgrade(&press);
        let click = listen_input(
            root,
            "click",
            move |_| {
                if let Some(press) = weak.upgrade() {
                    press.preview();
                }
                Ok(())
            },
            InputListenerOptions::default(),
        )
        .ok();
        Some(Self {
            press,
            _click: click,
            _focus: FocusRetention::attach(root),
        })
    }
}

struct FocusRetention {
    state: Rc<FocusState>,
    _listeners: [InputSubscription; 2],
}

struct FocusState {
    mark: HtmlElement,
    view: Window,
    observer: RefCell<Option<MutationObserver>>,
    generation: Cell<u32>,
    pending: Cell<Option<Move>>,
    _observer_callback: Closure<dyn FnMut(Array)>,
}

#[derive(Clone, Copy, Default)]
struct Move {
    was_removed: bool,
    was_added: bool,
}

impl FocusRetention {
    fn attach(mark: &DomElement) -> Option<Self> {
        let document = mark.owner_document()?;
        let view = document.default_view()?;
        let mark = mark.dyn_ref::<HtmlElement>()?.clone();
        let state = Rc::new_cyclic(|weak: &std::rc::Weak<FocusState>| {
            let weak = weak.clone();
            let callback = Closure::<dyn FnMut(Array)>::own_aborting(move |records| {
                if let Some(state) = weak.upgrade() {
                    state.collect(&records);
                }
            });
            let observer = MutationObserver::new(callback.as_ref().unchecked_ref()).ok();
            FocusState {
                mark,
                view,
                observer: RefCell::new(observer),
                generation: Cell::new(0),
                pending: Cell::new(None),
                _observer_callback: callback,
            }
        });
        let target: &EventTarget = state.mark.as_ref();
        let weak = Rc::downgrade(&state);
        let focus = listen_input(
            target,
            "focus",
            move |_| {
                if let Some(state) = weak.upgrade() {
                    state.focus();
                }
                Ok(())
            },
            InputListenerOptions::default(),
        )
        .ok()?;
        let weak = Rc::downgrade(&state);
        let blur = listen_input(
            target,
            "blur",
            move |_| {
                if let Some(state) = weak.upgrade() {
                    state.blur();
                }
                Ok(())
            },
            InputListenerOptions::default(),
        )
        .ok()?;
        if document.active_element().as_ref() == Some(state.mark.as_ref()) {
            state.focus();
        }
        Some(Self {
            state,
            _listeners: [focus, blur],
        })
    }
}

impl Drop for FocusRetention {
    fn drop(&mut self) {
        self.state.disconnect();
    }
}

impl FocusState {
    fn disconnect(&self) {
        if let Some(observer) = self.observer.borrow().as_ref() {
            observer.disconnect();
        }
        self.pending.set(None);
        self.generation.set(self.generation.get().wrapping_add(1));
    }

    fn focus(&self) {
        self.disconnect();
        if let Some(parent) = self.mark.parent_element()
            && let Some(observer) = self.observer.borrow().as_ref()
        {
            let options = Object::new();
            let _ = Reflect::set(&options, &"childList".into(), &true.into());
            let _ = observer.observe(&parent, &options);
        }
    }

    fn blur(self: &Rc<Self>) {
        self.pending.set(Some(Move::default()));
        let generation = self.generation.get();
        let weak = Rc::downgrade(self);
        // Dioxus may move the very same keyed anchor. Never steal focus from a
        // different control or restore a deliberately blurred/removed anchor.
        let task = Closure::once_into_js(move || {
            let Some(state) = weak
                .upgrade()
                .filter(|state| state.generation.get() == generation)
            else {
                return;
            };
            if let Some(observer) = state.observer.borrow().as_ref() {
                state.collect(&observer.take_records());
            }
            let should_restore = state
                .pending
                .get()
                .is_some_and(|moved| moved.was_added && moved.was_removed)
                && state.mark.is_connected()
                && state.mark.owner_document().is_some_and(|document| {
                    document.body().as_ref().is_some_and(|body| {
                        document.active_element().as_ref() == Some(body.as_ref())
                    })
                });
            state.disconnect();
            if should_restore {
                let options = FocusOptions::new();
                options.set_prevent_scroll(true);
                let _ = state.mark.focus_with_options(&options);
            }
        });
        self.view.queue_microtask(task.unchecked_ref());
    }

    fn collect(&self, records: &Array) {
        let Some(mut moved) = self.pending.get() else {
            return;
        };
        for record in records.iter() {
            let includes = |field: &str| {
                Reflect::get(&record, &field.into())
                    .ok()
                    .and_then(|value| value.dyn_into::<web_sys::NodeList>().ok())
                    .is_some_and(|nodes| {
                        (0..nodes.length())
                            .any(|index| nodes.item(index).as_ref() == Some(self.mark.as_ref()))
                    })
            };
            moved.was_added |= includes("addedNodes");
            moved.was_removed |= includes("removedNodes");
        }
        self.pending.set(Some(moved));
    }
}
