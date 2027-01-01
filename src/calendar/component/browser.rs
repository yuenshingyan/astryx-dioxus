use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Date, Function, Object, Reflect};
use web_sys::{Element, HtmlElement, KeyboardEvent};

use super::date_navigation::{offset_days, offset_months};
use super::{DateParts, month_index, parse_date};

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

pub(in crate::calendar) fn local_today() -> Option<DateParts> {
    let now = Date::new_0();
    let year = now.get_full_year() as usize;
    let month = now.get_month() as usize + 1;
    let day = now.get_date() as usize;
    ((1..=9999).contains(&year) && (1..=12).contains(&month) && day > 0)
        .then_some((year, month, day))
}

pub(in crate::calendar) fn iso_date((year, month, day): DateParts) -> String {
    format!("{year:04}-{month:02}-{day:02}")
}

pub(in crate::calendar) fn is_within_bounds(root: &Element, target: DateParts) -> bool {
    let bound = |name| root.get_attribute(name).as_deref().and_then(parse_date);
    bound("data-min").is_none_or(|min| target >= min)
        && bound("data-max").is_none_or(|max| target <= max)
}

pub(in crate::calendar) fn is_rtl(root: &Element) -> bool {
    web_sys::window()
        .and_then(|window| window.get_computed_style(root).ok().flatten())
        .and_then(|style| style.get_property_value("direction").ok())
        .is_some_and(|direction| direction == "rtl")
}

pub(super) fn use_focus_controller(
    id: String,
    change_month: impl Fn(DateParts) + 'static,
) -> impl Fn() {
    let active = use_hook(|| Rc::new(RefCell::new(None::<FocusController>)));
    let cleanup = Rc::clone(&active);
    use_drop(move || drop(cleanup.borrow_mut().take()));
    let change_month: Rc<dyn Fn(DateParts)> = Rc::new(change_month);
    move || {
        drop(active.borrow_mut().take());
        if let Some(grid) = web_sys::window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(&id))
        {
            *active.borrow_mut() = FocusController::install(grid, Rc::clone(&change_month));
        }
    }
}

struct FocusController {
    grid: Element,
    observer: MutationObserver,
    _after_render: Closure<dyn Fn()>,
    on_key: Closure<dyn Fn(KeyboardEvent)>,
}

impl FocusController {
    fn install(grid: Element, change_month: Rc<dyn Fn(DateParts)>) -> Option<Self> {
        let pending = Rc::new(Cell::new(None));
        let after_render = Closure::<dyn Fn()>::own_aborting({
            let grid = grid.clone();
            let pending = Rc::clone(&pending);
            move || {
                // A month change patches the day buttons. Don't retake focus if the user left.
                if let Some(target) = pending.take()
                    && let Some(document) = grid.owner_document()
                    && let Some(active) = document.active_element()
                    && (grid.contains(Some(&active))
                        || document
                            .body()
                            .is_some_and(|body| body.is_same_node(Some(&active))))
                {
                    focus_day(&grid, target);
                }
            }
        });
        let options = Object::new();
        let attributes = Array::of1(&JsValue::from_str("data-month"));
        Reflect::set(&options, &JsValue::from_str("attributeFilter"), &attributes).ok()?;
        let observer = MutationObserver::new(after_render.as_js_value().unchecked_ref()).ok()?;
        observer.observe(&grid, &options).ok()?;
        let on_key = Closure::<dyn Fn(KeyboardEvent)>::own_aborting({
            let grid = grid.clone();
            move |event| move_focus(&grid, &event, &pending, change_month.as_ref())
        });
        let controller = Self {
            grid,
            observer,
            _after_render: after_render,
            on_key,
        };
        controller
            .grid
            .add_event_listener_with_callback(
                "keydown",
                controller.on_key.as_js_value().unchecked_ref(),
            )
            .ok()?;
        Some(controller)
    }
}

impl Drop for FocusController {
    fn drop(&mut self) {
        self.observer.disconnect();
        let _ = self.grid.remove_event_listener_with_callback(
            "keydown",
            self.on_key.as_js_value().unchecked_ref(),
        );
    }
}

fn move_focus(
    grid: &Element,
    event: &KeyboardEvent,
    pending: &Cell<Option<DateParts>>,
    change_month: &dyn Fn(DateParts),
) {
    let key = event.key();
    let is_page = matches!(key.as_str(), "PageUp" | "PageDown");
    if event.alt_key() || event.meta_key() || event.ctrl_key() || (event.shift_key() && !is_page) {
        return;
    }
    let Some(button) = event
        .target()
        .and_then(|target| target.dyn_into::<Element>().ok())
    else {
        return;
    };
    let Some(date) = button
        .get_attribute("data-date")
        .as_deref()
        .and_then(parse_date)
    else {
        return;
    };
    let target = match key.as_str() {
        "Home" | "End" => {
            event.prevent_default();
            focus_row_edge(&button, key == "End");
            return;
        }
        "ArrowLeft" => offset_days(date, if is_rtl(grid) { 1 } else { -1 }),
        "ArrowRight" => offset_days(date, if is_rtl(grid) { -1 } else { 1 }),
        "ArrowUp" => offset_days(date, -7),
        "ArrowDown" => offset_days(date, 7),
        "PageUp" | "PageDown" => {
            let direction = if key == "PageUp" { -1 } else { 1 };
            let step = direction * if event.shift_key() { 12 } else { 1 };
            offset_months(date, step)
        }
        _ => return,
    };
    event.prevent_default();
    if let Some(target) = target.filter(|&date| is_within_bounds(grid, date)) {
        if month_index(target) == month_index(date) {
            focus_day(grid, target);
        } else {
            pending.set(Some(target));
            change_month(target);
        }
    }
}

fn focus_day(grid: &Element, target: DateParts) {
    let selector = format!("button[data-date=\"{}\"]:enabled", iso_date(target));
    if let Ok(Some(button)) = grid.query_selector(&selector)
        && let Ok(button) = button.dyn_into::<HtmlElement>()
    {
        let _ = button.focus();
    }
}

fn focus_row_edge(button: &Element, is_end: bool) {
    if let Ok(Some(row)) = button.closest("tr")
        && let Ok(days) = row.query_selector_all("button[data-date]:enabled")
    {
        let i = if is_end {
            days.length().saturating_sub(1)
        } else {
            0
        };
        if let Some(button) = days
            .item(i)
            .and_then(|node| node.dyn_into::<HtmlElement>().ok())
        {
            let _ = button.focus();
        }
    }
}
