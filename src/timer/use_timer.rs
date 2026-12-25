use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
use self::browser::use_timer as use_browser_timer;

pub(super) fn use_timer(id: String, config: (Option<f64>, bool)) -> EventHandler<MountedEvent> {
    #[cfg(target_arch = "wasm32")]
    {
        use_browser_timer(id, config)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (id, config);
        use_callback(|_: MountedEvent| {})
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use std::cell::{Cell, RefCell};
    use std::rc::Rc;

    use dioxus::prelude::*;
    use wasm_bindgen::{JsCast, JsValue, closure::Closure};
    use web_sys::js_sys::{Date, Number};
    use web_sys::{Element as DomElement, Node, Window};

    struct Clock {
        node: DomElement,
        view: Window,
        mounted_at: f64,
        active: Cell<Option<(f64, bool)>>,
        is_live: Cell<bool>,
        timer: Cell<Option<i32>>,
        callback: RefCell<Option<Closure<dyn FnMut()>>>,
    }

    fn number(value: f64) -> Result<String, JsValue> {
        // Native Number formatting retains ECMAScript's exponent thresholds
        // for every finite start_time accepted by the public component.
        Number::from(value)
            .to_string_with_radix(10)
            .map(String::from)
    }

    fn padded(value: f64) -> Result<String, JsValue> {
        let text = number(value)?;
        Ok(if text.len() < 2 {
            format!("0{text}")
        } else {
            text
        })
    }

    fn reading(now: f64, start: f64, is_clock: bool) -> Result<(String, String, i32), JsValue> {
        let elapsed = (now - start).max(0.0);
        let seconds = (elapsed / 1000.0).floor();
        let hours = (seconds / 3600.0).floor();
        let minutes = (seconds / 60.0).floor();
        let has_minute_precision = !is_clock && hours > 0.0;
        let text = if is_clock {
            let prefix = if hours > 0.0 {
                format!("{}:{}", number(hours)?, padded(minutes % 60.0)?)
            } else {
                number(minutes)?
            };
            format!("{prefix}:{}", padded(seconds % 60.0)?)
        } else if has_minute_precision {
            format!("{}h {}m", number(hours)?, padded(minutes % 60.0)?)
        } else if minutes > 0.0 {
            format!("{}m {}s", number(minutes)?, padded(seconds % 60.0)?)
        } else {
            format!("{}s", number(seconds)?)
        };
        let datetime = format!(
            "PT{}S",
            number(if has_minute_precision {
                minutes * 60.0
            } else {
                seconds
            })?
        );
        let precision = if has_minute_precision {
            60_000.0
        } else {
            1000.0
        };
        let delay = if now < start {
            (start - now + 1000.0).min(f64::from(i32::MAX))
        } else {
            precision - elapsed % precision
        };
        Ok((text, datetime, delay.ceil() as i32))
    }

    impl Clock {
        fn new(node: DomElement) -> Option<Rc<Self>> {
            let view = node.owner_document()?.default_view()?;
            let clock = Rc::new(Self {
                node,
                view,
                mounted_at: Date::now(),
                active: Cell::new(None),
                is_live: Cell::new(true),
                timer: Cell::new(None),
                callback: RefCell::new(None),
            });
            let current = Rc::downgrade(&clock);
            clock
                .callback
                .replace(Some(Closure::<dyn FnMut()>::own_aborting(move || {
                    if let Some(clock) = current.upgrade() {
                        clock.timer.set(None);
                        clock.tick();
                    }
                })));
            Some(clock)
        }

        fn clear_timeout(&self) {
            if let Some(handle) = self.timer.take() {
                self.view.clear_timeout_with_handle(handle);
            }
        }

        fn configure(&self, (start, is_clock): (Option<f64>, bool)) {
            let next = (start.unwrap_or(self.mounted_at), is_clock);
            if self.active.get() == Some(next) {
                return;
            }
            self.active.set(Some(next));
            self.clear_timeout();
            self.tick();
        }

        fn tick(&self) {
            if !self.is_live.get() || !self.node.is_connected() {
                return;
            }
            let Some((start, is_clock)) = self.active.get() else {
                return;
            };
            let Ok((text, datetime, delay)) = reading(Date::now(), start, is_clock) else {
                return;
            };
            if let Some(text_node) = self.node.first_child()
                && text_node.node_type() == Node::TEXT_NODE
                && text_node.node_value().as_deref() != Some(text.as_str())
            {
                text_node.set_node_value(Some(&text));
            }
            if self.node.get_attribute("datetime").as_deref() != Some(datetime.as_str()) {
                let _ = self.node.set_attribute("datetime", &datetime);
            }
            if self.is_live.get()
                && let Some(callback) = self.callback.borrow().as_ref()
                && let Ok(handle) = self
                    .view
                    .set_timeout_with_callback_and_timeout_and_arguments_0(
                        callback.as_ref().unchecked_ref(),
                        delay,
                    )
            {
                self.timer.set(Some(handle));
            }
        }

        fn stop(&self) {
            self.is_live.set(false);
            self.clear_timeout();
        }
    }

    impl Drop for Clock {
        fn drop(&mut self) {
            self.stop();
        }
    }

    fn release(slot: &RefCell<Option<Rc<Clock>>>) {
        let previous = slot.borrow_mut().take();
        if let Some(clock) = previous {
            clock.stop();
        }
    }

    fn mounted_node(id: &str, event: &MountedEvent) -> Option<DomElement> {
        let data = event.data();
        let document = data.downcast::<DomElement>()?.owner_document()?;
        let nodes = document.query_selector_all("[data-astryx-timer-id]").ok()?;
        (0..nodes.length())
            .filter_map(|index| nodes.item(index))
            .map(|node| node.unchecked_into::<DomElement>())
            .find(|node| node.get_attribute("data-astryx-timer-id").as_deref() == Some(id))
    }

    pub(super) fn use_timer(id: String, config: (Option<f64>, bool)) -> EventHandler<MountedEvent> {
        let mut mounted = use_signal(|| None::<MountedEvent>);
        let controller = use_hook(|| Rc::new(RefCell::new(None::<Rc<Clock>>)));
        let cleanup = controller.clone();
        use_drop(move || release(&cleanup));
        let state = controller.clone();
        use_effect(use_reactive(&config, move |config| {
            let event = mounted();
            let previous = state.borrow().clone();
            if let Some(clock) = previous {
                clock.configure(config);
            } else if let Some(node) = event.as_ref().and_then(|event| mounted_node(&id, event))
                && let Some(clock) = Clock::new(node)
            {
                clock.configure(config);
                state.replace(Some(clock));
            }
        }));
        use_callback(move |event: MountedEvent| {
            release(&controller);
            mounted.set(Some(event));
        })
    }
}
