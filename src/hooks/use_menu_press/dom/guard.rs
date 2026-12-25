use std::cell::{Cell, RefCell};

use web_sys::{Element, Window};

use super::super::MenuPressPointerType;
use super::browser::{Listener, Timer, Touches, click_detail, target_node};

const CLICK_GUARD_MS: i32 = 400;

thread_local! {
    static ACTIVATION_DEPTH: Cell<usize> = const { Cell::new(0) };
    static GUARDS: RefCell<Vec<(Window, Guard)>> = const { RefCell::new(Vec::new()) };
}

pub(super) fn is_active() -> bool {
    ACTIVATION_DEPTH.get() != 0
}

pub(super) struct Activation;

impl Activation {
    pub(super) fn enter() -> Self {
        ACTIVATION_DEPTH.set(ACTIVATION_DEPTH.get() + 1);
        Self
    }
}

impl Drop for Activation {
    fn drop(&mut self) {
        ACTIVATION_DEPTH.set(ACTIVATION_DEPTH.get() - 1);
    }
}

struct Guard {
    _listeners: Vec<Listener>,
    _timer: Timer,
}

fn stop(view: &Window) {
    let guard = GUARDS.with_borrow_mut(|guards| {
        let index = guards.iter().position(|(owner, _)| owner == view)?;
        Some(guards.swap_remove(index))
    });
    drop(guard);
}

pub(super) fn install(
    view: &Window,
    pointer: MenuPressPointerType,
    touch_id: Option<i32>,
    trigger_click: Option<Element>,
) {
    stop(view);
    if let Some(guard) = bind(view, pointer, touch_id, trigger_click) {
        GUARDS.with_borrow_mut(|guards| guards.push((view.clone(), guard)));
    }
}

// A release can unmount its own menu before the browser dispatches click. The
// guard owns only this window's short-lived native listeners, not the hook.
fn bind(
    view: &Window,
    pointer: MenuPressPointerType,
    touch_id: Option<i32>,
    trigger_click: Option<Element>,
) -> Option<Guard> {
    let owner = view.clone();
    let down = Listener::bind(view, "pointerdown", true, move |_| stop(&owner))?;
    let owner = view.clone();
    let click = Listener::bind(view, "click", true, move |event| {
        if click_detail(&event) == Some(0) || is_active() {
            return;
        }
        stop(&owner);
        let target = target_node(&event);
        if trigger_click
            .as_ref()
            .is_some_and(|trigger| trigger.contains(target.as_ref()))
        {
            return;
        }
        event.prevent_default();
        event.stop_immediate_propagation();
    })?;
    let mut listeners = vec![down, click];
    if pointer == MenuPressPointerType::Touch {
        let owner = view.clone();
        listeners.push(Listener::bind_passive(
            view,
            "touchend",
            false,
            false,
            move |event| {
                if touch_id.is_some_and(|id| {
                    !Touches::changed(&event).is_some_and(|changed| changed.has_id(id))
                }) {
                    return;
                }
                if event.cancelable() {
                    event.prevent_default();
                    stop(&owner);
                }
            },
        )?);
    }
    let owner = view.clone();
    let timer = Timer::start(view, CLICK_GUARD_MS, false, move || stop(&owner))?;
    Some(Guard {
        _listeners: listeners,
        _timer: timer,
    })
}
