use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Function, Object, Reflect};
use web_sys::{Element, Event, FocusOptions, HtmlElement, KeyboardEvent};

use super::super::component::browser::{is_rtl, is_within_bounds, iso_date, local_today};
use super::super::component::date_navigation::offset_days;
use super::super::component::{DateParts, gregorian_day_index, parse_date};

#[wasm_bindgen]
extern "C" {
    type MutationObserver;

    #[wasm_bindgen(constructor, catch)]
    fn new(callback: &Function) -> Result<MutationObserver, JsValue>;

    #[wasm_bindgen(method, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(method)]
    fn disconnect(this: &MutationObserver);
}

pub(super) fn use_controller(
    id: String,
    change_month: impl Fn(DateParts) + 'static,
) -> impl Fn(bool) {
    let controller = use_hook(|| Rc::new(RefCell::new(None::<RangeFocusController>)));
    let cleanup = Rc::clone(&controller);
    use_drop(move || drop(cleanup.borrow_mut().take()));
    let change_month: Rc<dyn Fn(DateParts)> = Rc::new(change_month);
    move |choose_today| {
        drop(controller.borrow_mut().take());
        if let Some(root) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(&id))
        {
            *controller.borrow_mut() =
                RangeFocusController::install(root, choose_today, Rc::clone(&change_month));
        }
    }
}

struct RangeFocusController {
    root: Element,
    observer: MutationObserver,
    _after_render: Closure<dyn Fn()>,
    on_key: Closure<dyn Fn(KeyboardEvent)>,
    on_focus: Closure<dyn Fn(Event)>,
}

impl RangeFocusController {
    fn install(
        root: Element,
        choose_today: bool,
        change_month: Rc<dyn Fn(DateParts)>,
    ) -> Option<Self> {
        let state = Rc::new(RovingFocus::default());
        let after_render = Closure::<dyn Fn()>::own_aborting({
            let root = root.clone();
            let state = Rc::clone(&state);
            move || state.sync(&root)
        });
        let options = Object::new();
        for option in ["childList", "subtree"] {
            Reflect::set(&options, &JsValue::from_str(option), &JsValue::TRUE).ok()?;
        }
        let observer = MutationObserver::new(after_render.as_js_value().unchecked_ref()).ok()?;
        observer.observe(&root, &options).ok()?;
        let on_key = Closure::<dyn Fn(KeyboardEvent)>::own_aborting({
            let root = root.clone();
            let state = Rc::clone(&state);
            let change_month = Rc::clone(&change_month);
            move |event| state.move_focus(&root, &event, change_month.as_ref())
        });
        let on_focus = Closure::<dyn Fn(Event)>::own_aborting({
            let root = root.clone();
            let state = Rc::clone(&state);
            move |event: Event| {
                if let Some(date) = event
                    .target()
                    .and_then(|target| target.dyn_into::<Element>().ok())
                    .as_ref()
                    .and_then(button_date)
                {
                    state.active.set(Some(date));
                    state.sync(&root);
                }
            }
        });
        let controller = Self {
            root,
            observer,
            _after_render: after_render,
            on_key,
            on_focus,
        };
        controller
            .root
            .add_event_listener_with_callback(
                "keydown",
                controller.on_key.as_js_value().unchecked_ref(),
            )
            .ok()?;
        controller
            .root
            .add_event_listener_with_callback(
                "focusin",
                controller.on_focus.as_js_value().unchecked_ref(),
            )
            .ok()?;
        if choose_today && let Some(today) = local_today() {
            state.active.set(Some(today));
            change_month(today);
            state.sync(&controller.root);
            // If today's month has yet to render, keep today as the next tab stop without autofocus.
            if is_within_bounds(&controller.root, today) {
                state.active.set(Some(today));
            }
        } else {
            state.sync(&controller.root);
        }
        Some(controller)
    }
}

impl Drop for RangeFocusController {
    fn drop(&mut self) {
        self.observer.disconnect();
        let _ = self.root.remove_event_listener_with_callback(
            "keydown",
            self.on_key.as_js_value().unchecked_ref(),
        );
        let _ = self.root.remove_event_listener_with_callback(
            "focusin",
            self.on_focus.as_js_value().unchecked_ref(),
        );
    }
}

#[derive(Default)]
struct RovingFocus {
    active: Cell<Option<DateParts>>,
    pending: Cell<Option<DateParts>>,
}

impl RovingFocus {
    fn sync(&self, root: &Element) {
        let Ok(nodes) = root.query_selector_all("button[data-range-day]") else {
            return;
        };
        let buttons: Vec<_> = (0..nodes.length())
            .filter_map(|i| nodes.item(i)?.dyn_into::<HtmlElement>().ok())
            .collect();
        let pending = self.pending.get();
        let preferred = pending.or(self.active.get());
        let enabled = || {
            buttons
                .iter()
                .filter(|button| !button.has_attribute("aria-disabled"))
        };
        let target = buttons
            .iter()
            .find(|button| button_date(button) == preferred)
            .or_else(|| {
                enabled().find(|button| {
                    button
                        .closest("[aria-selected=true]")
                        .is_ok_and(|node| node.is_some())
                })
            })
            .or_else(|| enabled().next())
            .or_else(|| buttons.first());
        let Some(target) = target else { return };
        for button in &buttons {
            button.set_tab_index(if button == target { 0 } else { -1 });
        }
        let date = button_date(target);
        self.active.set(date);
        if pending.is_some() && date == pending {
            // Clear before focusing: the synchronous focusin event also reconciles the tab stop.
            self.pending.set(None);
            focus_day(target);
        }
    }

    fn move_focus(&self, root: &Element, event: &KeyboardEvent, change_month: &dyn Fn(DateParts)) {
        if event.alt_key() || event.ctrl_key() || event.meta_key() || event.is_composing() {
            return;
        }
        let Some((year, month, day)) = event
            .target()
            .and_then(|target| target.dyn_into::<Element>().ok())
            .as_ref()
            .and_then(button_date)
        else {
            return;
        };
        let week_start = root
            .get_attribute("data-week-start")
            .and_then(|value| value.parse::<usize>().ok())
            .unwrap_or_default()
            % 7;
        let weekday =
            ((gregorian_day_index(year, month, day) as usize + 1 + 7 - week_start) % 7) as isize;
        let offset = match event.key().as_str() {
            "ArrowLeft" => {
                if is_rtl(root) {
                    1
                } else {
                    -1
                }
            }
            "ArrowRight" => {
                if is_rtl(root) {
                    -1
                } else {
                    1
                }
            }
            "ArrowUp" => -7,
            "ArrowDown" => 7,
            "Home" => -weekday,
            "End" => 6 - weekday,
            _ => return,
        };
        event.prevent_default();
        let Some(target) = offset_days((year, month, day), offset)
            .filter(|&target| is_within_bounds(root, target))
        else {
            return;
        };
        let selector = format!("button[data-range-day=\"{}\"]", iso_date(target));
        if let Ok(Some(button)) = root.query_selector(&selector)
            && let Ok(button) = button.dyn_into::<HtmlElement>()
        {
            // Rejected days remain focusable so their reasons can be discovered.
            focus_day(&button);
        } else {
            self.pending.set(Some(target));
            change_month(target);
        }
    }
}

fn button_date(button: &Element) -> Option<DateParts> {
    button
        .get_attribute("data-range-day")
        .as_deref()
        .and_then(parse_date)
}

fn focus_day(button: &HtmlElement) {
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    let _ = button.focus_with_options(&options);
}
