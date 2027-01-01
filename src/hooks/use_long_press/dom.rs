use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::Date;
use web_sys::{Element as DomElement, Event as DomEvent, EventTarget, Window};

use super::bindings::{ClockWindow, ListenerTarget, Performance, TouchEvent, TouchList};
use super::state::{Action, Configuration, Contact, Hold, event_time};
use super::{LongPressPoint, UseLongPressOptions};

pub(super) fn use_binding(options: UseLongPressOptions) -> Callback<MountedEvent> {
    let binding = use_hook(|| Rc::new(RefCell::new(None::<Binding>)));
    let cleanup = binding.clone();
    use_drop(move || drop(cleanup.take()));

    let report = use_callback(move |point| {
        if !options.disabled {
            options.on_long_press.call(point);
        }
    });
    let config = Configuration::from(options);
    let configured = binding.clone();
    use_effect(use_reactive((&config,), move |(config,)| {
        if let Some(binding) = configured.borrow().as_ref() {
            binding.detector.configure(config);
        }
    }));

    use_callback(move |event: MountedEvent| {
        let data = event.data();
        let Some(target) = data.downcast::<DomElement>() else {
            return;
        };
        drop(binding.take());
        binding.replace(Binding::install(target.clone(), config, report).ok());
    })
}

struct Binding {
    detector: Rc<Detector>,
    _listeners: [Listener; 4],
}

impl Binding {
    fn install(
        target: DomElement,
        config: Configuration,
        report: Callback<LongPressPoint>,
    ) -> Result<Self, JsValue> {
        let detector = Rc::new(Detector {
            target,
            config: Cell::new(config),
            report,
            pending: RefCell::new(None),
        });
        let listen = |name, phase| {
            let weak = Rc::downgrade(&detector);
            Listener::install(detector.target.as_ref(), name, move |event| {
                if let Some(detector) = weak.upgrade() {
                    detector.on_touch(phase, &event);
                }
            })
        };
        let listeners = [
            listen("touchstart", TouchPhase::Start)?,
            listen("touchmove", TouchPhase::Move)?,
            listen("touchend", TouchPhase::End)?,
            listen("touchcancel", TouchPhase::End)?,
        ];
        Ok(Self {
            detector,
            _listeners: listeners,
        })
    }
}

impl Drop for Binding {
    fn drop(&mut self) {
        self.detector.cancel();
    }
}

#[derive(Clone, Copy)]
enum TouchPhase {
    Start,
    Move,
    End,
    OtherStart,
}

struct Detector {
    target: DomElement,
    config: Cell<Configuration>,
    report: Callback<LongPressPoint>,
    pending: RefCell<Option<PendingPress>>,
}

impl Detector {
    fn configure(&self, config: Configuration) {
        self.config.set(config);
        if config.is_disabled {
            self.cancel();
        }
    }

    fn on_touch(self: &Rc<Self>, phase: TouchPhase, event: &DomEvent) {
        let touch_event = event.unchecked_ref::<TouchEvent>();
        if matches!(phase, TouchPhase::Start) {
            self.start(event, touch_event);
            return;
        }

        let action = {
            let pending = self.pending.borrow();
            let Some(press) = pending.as_ref() else {
                return;
            };
            let time = event_time(event.time_stamp(), press.clock.now(), Date::now());
            match phase {
                TouchPhase::Start => return,
                TouchPhase::Move => press.hold.on_move(
                    single_contact(touch_event.touches()),
                    time,
                    self.config.get().tolerance,
                ),
                TouchPhase::End => {
                    let has_contact = touch_event.changed_touches().is_some_and(|touches| {
                        (0..touches.length())
                            .filter_map(|index| touches.item(index))
                            .any(|touch| touch.identifier() == press.hold.contact.id)
                    });
                    press.hold.on_interrupt(has_contact, time)
                }
                TouchPhase::OtherStart => {
                    let has_multiple_contacts =
                        touch_event.touches().is_some_and(|list| list.length() > 1);
                    press.hold.on_interrupt(has_multiple_contacts, time)
                }
            }
        };
        self.apply(action);
    }

    fn start(self: &Rc<Self>, event: &DomEvent, touch_event: &TouchEvent) {
        let config = self.config.get();
        if config.is_disabled || !self.target.is_connected() {
            return;
        }
        let Some(contact) = single_contact(touch_event.touches()) else {
            return;
        };
        self.cancel();
        let Some(document) = self.target.owner_document() else {
            return;
        };
        let Some(view) = touch_event.view().or_else(|| document.default_view()) else {
            return;
        };
        let Some(clock) = view.unchecked_ref::<ClockWindow>().performance() else {
            return;
        };
        let start = event_time(event.time_stamp(), clock.now(), Date::now());
        let hold = Hold::new(contact, start, config.delay_ms);
        let remaining = hold.remaining_ms(clock.now(), config.delay_ms);

        // The second finger need not land inside this target's event path.
        let weak = Rc::downgrade(self);
        let Ok(other_start) = Listener::install(document.as_ref(), "touchstart", move |event| {
            if let Some(detector) = weak.upgrade() {
                detector.on_touch(TouchPhase::OtherStart, &event);
            }
        }) else {
            return;
        };

        let token = Rc::new(());
        let timer_token = token.clone();
        let weak = Rc::downgrade(self);
        let mut timer = Timer::new(view, move || {
            if let Some(detector) = weak.upgrade() {
                detector.on_timer(&timer_token);
            }
        });
        if timer.schedule(remaining).is_ok() {
            self.pending.replace(Some(PendingPress {
                hold,
                clock,
                token,
                timer,
                timer_phase: TimerPhase::Initial,
                _other_start: other_start,
            }));
        }
    }

    fn on_timer(&self, token: &Rc<()>) {
        let action = {
            let mut pending = self.pending.borrow_mut();
            let Some(press) = pending
                .as_mut()
                .filter(|press| Rc::ptr_eq(&press.token, token))
            else {
                return;
            };
            if matches!(press.timer_phase, TimerPhase::Initial)
                && press.hold.should_yield_timer(press.clock.now())
            {
                // When late, let queued input veto a hold whose physical lift was early.
                press.timer_phase = TimerPhase::Deferred;
                if press.timer.schedule(0).is_ok() {
                    return;
                }
                Action::Cancel
            } else {
                Action::Report
            }
        };
        self.apply(action);
    }

    fn apply(&self, action: Action) {
        match action {
            Action::Keep => (),
            Action::Cancel => self.cancel(),
            Action::Report => {
                let point = self.pending.take().map(|press| press.hold.contact.point);
                // Release the old timer and listener before entering application code.
                if let Some(point) = point.filter(|_| self.target.is_connected()) {
                    self.report.call(point);
                }
            }
        }
    }

    fn cancel(&self) {
        drop(self.pending.take());
    }
}

fn single_contact(touches: Option<TouchList>) -> Option<Contact> {
    let touch = touches.filter(|touches| touches.length() == 1)?.item(0)?;
    Some(Contact {
        id: touch.identifier(),
        point: LongPressPoint {
            x: touch.client_x(),
            y: touch.client_y(),
        },
    })
}

struct PendingPress {
    hold: Hold,
    clock: Performance,
    token: Rc<()>,
    timer: Timer,
    timer_phase: TimerPhase,
    _other_start: Listener,
}

enum TimerPhase {
    Initial,
    Deferred,
}

struct Timer {
    view: Window,
    callback: Closure<dyn Fn()>,
    id: Option<i32>,
}

impl Timer {
    fn new(view: Window, callback: impl Fn() + 'static) -> Self {
        Self {
            view,
            callback: Closure::<dyn Fn()>::own_assert_unwind_safe(callback),
            id: None,
        }
    }

    fn schedule(&mut self, delay_ms: i32) -> Result<(), JsValue> {
        self.id = Some(
            self.view
                .set_timeout_with_callback_and_timeout_and_arguments_0(
                    self.callback.as_ref().unchecked_ref(),
                    delay_ms,
                )?,
        );
        Ok(())
    }
}

impl Drop for Timer {
    fn drop(&mut self) {
        if let Some(id) = self.id {
            self.view.clear_timeout_with_handle(id);
        }
    }
}

struct Listener {
    target: EventTarget,
    name: &'static str,
    callback: Closure<dyn Fn(DomEvent)>,
}

impl Listener {
    fn install(
        target: &EventTarget,
        name: &'static str,
        callback: impl Fn(DomEvent) + 'static,
    ) -> Result<Self, JsValue> {
        let callback = Closure::<dyn Fn(DomEvent)>::own_assert_unwind_safe(callback);
        ListenerTarget::add_capture_listener(target, name, callback.as_ref())?;
        Ok(Self {
            target: target.clone(),
            name,
            callback,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self.target.remove_event_listener_with_callback_and_bool(
            self.name,
            self.callback.as_ref().unchecked_ref(),
            true,
        );
    }
}
