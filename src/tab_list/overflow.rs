use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{CssStyleDeclaration, Element, Event, EventTarget, Window};

use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::shared_resize_observer::{ResizeCallback, ResizeSubscription, observe_resize};

const LEFT_FADE: &str = "data-tab-overflow-left";
const RIGHT_FADE: &str = "data-tab-overflow-right";
const STOP: &str = ".astryx-tab[data-tab-value]";
const SELECTED: &str = ".astryx-tab[data-tab-value]:is([aria-current=true], [aria-selected=true])";
const BOUNDARY: &str = "[data-astryx-tab-list-owner], [popover]";
const REDUCED_MOTION: &str = "(prefers-reduced-motion: reduce)";

#[wasm_bindgen]
extern "C" {
    type MutationObserver;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);

    type MutationRecord;

    #[wasm_bindgen(method, getter, structural, js_name = attributeName)]
    fn attribute_name(this: &MutationRecord) -> Option<String>;

    #[wasm_bindgen(method, getter, structural)]
    fn target(this: &MutationRecord) -> JsValue;

    type ScrollElement;

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn rect(this: &ScrollElement) -> BoxRect;

    #[wasm_bindgen(method, getter, structural, js_name = scrollLeft)]
    fn scroll_left(this: &ScrollElement) -> f64;

    #[wasm_bindgen(method, structural, catch, js_name = scrollBy)]
    fn scroll_by(this: &ScrollElement, options: &Object) -> Result<(), JsValue>;

    type BoxRect;

    #[wasm_bindgen(method, getter, structural)]
    fn left(this: &BoxRect) -> f64;

    #[wasm_bindgen(method, getter, structural)]
    fn right(this: &BoxRect) -> f64;

    #[wasm_bindgen(method, getter, structural)]
    fn width(this: &BoxRect) -> f64;
}

struct Observation {
    native: MutationObserver,
    _callback: Closure<dyn Fn(Array)>,
}

impl Observation {
    fn new(view: &Window, callback: impl Fn(Array) + 'static) -> Option<Self> {
        let constructor: Function = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into()
            .ok()?;
        let callback = Closure::own_aborting(callback);
        let native = Reflect::construct(&constructor, &Array::of1(callback.as_js_value()))
            .ok()?
            .unchecked_into();
        Some(Self {
            native,
            _callback: callback,
        })
    }

    fn watch(&self, element: &Element, attributes: &[&str], has_content: bool) {
        let options = Object::new();
        let filter: Array = attributes
            .iter()
            .map(|name| JsValue::from_str(name))
            .collect();
        let _ = Reflect::set(&options, &"attributeFilter".into(), filter.as_ref());
        if has_content {
            for flag in ["subtree", "childList", "characterData"] {
                let _ = Reflect::set(&options, &flag.into(), &JsValue::TRUE);
            }
        }
        let _ = self.native.observe(element, &options);
    }
}

impl Drop for Observation {
    fn drop(&mut self) {
        self.native.disconnect();
    }
}

pub(super) struct TabOverflow {
    _mode: Observation,
    _state: Rc<Mode>,
}

impl TabOverflow {
    pub(super) fn attach(root: &Element, widget: &Element, strip: &Element) -> Option<Self> {
        let view = root.owner_document()?.default_view()?;
        let state = Rc::new(Mode {
            root: root.clone(),
            widget: widget.clone(),
            strip: strip.clone(),
            view,
            scrolling: RefCell::new(None),
        });
        let changed = Rc::downgrade(&state);
        let mode = Observation::new(&state.view, move |_| {
            if let Some(state) = changed.upgrade() {
                state.sync();
            }
        })?;
        mode.watch(root, &["data-scroll"], false);
        state.sync();
        Some(Self {
            _mode: mode,
            _state: state,
        })
    }
}

struct Mode {
    root: Element,
    widget: Element,
    strip: Element,
    view: Window,
    scrolling: RefCell<Option<Scrolling>>,
}

impl Mode {
    fn sync(&self) {
        if !self.root.has_attribute("data-scroll") {
            self.scrolling.borrow_mut().take();
        } else if self.scrolling.borrow().is_none() {
            let scrolling = Scrolling::attach(self);
            self.scrolling.replace(scrolling);
        }
    }
}

struct Scrolling {
    _mutations: Observation,
    _listeners: [InputSubscription; 5],
    _viewport: Option<ResizeSubscription>,
    _state: Rc<ScrollState>,
}

impl Scrolling {
    fn attach(mode: &Mode) -> Option<Self> {
        let state = Rc::new_cyclic(|owner: &std::rc::Weak<ScrollState>| {
            let resized = owner.clone();
            let framed = owner.clone();
            ScrollState {
                root: mode.root.clone(),
                widget: mode.widget.clone(),
                strip: mode.strip.clone(),
                view: mode.view.clone(),
                children: RefCell::new(Vec::new()),
                previous: RefCell::new(None),
                can_fade: Cell::new(true),
                selection_changed: Cell::new(false),
                frame: Cell::new(None),
                measure: Closure::own_aborting(move || {
                    if let Some(state) = framed.upgrade() {
                        state.frame.set(None);
                        state.measure();
                    }
                }),
                resize_callback: Rc::new(move |_| {
                    if let Some(state) = resized.upgrade() {
                        state.schedule();
                    }
                }),
            }
        });
        let changed = Rc::downgrade(&state);
        let mutations = Observation::new(&state.view, move |records| {
            if let Some(state) = changed.upgrade() {
                if records
                    .iter()
                    .any(|record| state.is_selection_mutation(record.unchecked_into()))
                {
                    state.selection_changed.set(true);
                }
                state.schedule();
            }
        })?;
        mutations.watch(
            &state.strip,
            &[
                "aria-current",
                "aria-selected",
                "class",
                "style",
                "dir",
                "hidden",
            ],
            true,
        );
        for ancestor in std::iter::successors(state.strip.parent_element(), |element| {
            element.parent_element()
        }) {
            mutations.watch(&ancestor, &["dir"], false);
        }
        let viewport = observe_resize(&state.strip, state.resize_callback.clone(), false);
        let listeners = [
            state.listen(state.strip.as_ref(), "scroll", true, |state, _| {
                state.update_fades()
            })?,
            state.listen(state.strip.as_ref(), "focusin", false, |state, _| {
                state.schedule()
            })?,
            state.listen(state.strip.as_ref(), "focusout", false, |state, _| {
                state.schedule()
            })?,
            state.listen(state.root.as_ref(), "mousedown", false, |state, event| {
                if state.scroll_button(&event).is_some() {
                    event.prevent_default();
                }
            })?,
            state.listen(state.root.as_ref(), "click", false, |state, event| {
                state.scroll_page(&event)
            })?,
        ];
        state.schedule();
        Some(Self {
            _mutations: mutations,
            _listeners: listeners,
            _viewport: viewport,
            _state: state,
        })
    }
}

struct Measurement {
    focus: Option<Element>,
    selection: Option<Element>,
    width: i32,
    content_width: i32,
}

struct ScrollState {
    root: Element,
    widget: Element,
    strip: Element,
    view: Window,
    children: RefCell<Vec<(Element, ResizeSubscription)>>,
    previous: RefCell<Option<Measurement>>,
    can_fade: Cell<bool>,
    selection_changed: Cell<bool>,
    frame: Cell<Option<i32>>,
    measure: Closure<dyn Fn()>,
    resize_callback: ResizeCallback,
}

impl ScrollState {
    fn listen(
        self: &Rc<Self>,
        target: &EventTarget,
        name: &str,
        is_passive: bool,
        handler: impl Fn(&Self, Event) + 'static,
    ) -> Option<InputSubscription> {
        let owner = Rc::downgrade(self);
        listen_input(
            target,
            name,
            move |event| {
                if let Some(state) = owner.upgrade() {
                    handler(&state, event);
                }
                Ok(())
            },
            InputListenerOptions {
                is_passive,
                ..InputListenerOptions::default()
            },
        )
        .ok()
    }

    fn schedule(&self) {
        if self.frame.get().is_none() {
            self.frame.set(
                self.view
                    .request_animation_frame(self.measure.as_js_value().unchecked_ref())
                    .ok(),
            );
        }
    }

    fn owns_stop(&self, item: &Element) -> bool {
        item.matches(STOP).unwrap_or(false)
            && item.closest(BOUNDARY).ok().flatten().as_ref() == Some(&self.widget)
    }

    fn is_selection_mutation(&self, record: MutationRecord) -> bool {
        matches!(
            record.attribute_name().as_deref(),
            Some("aria-current" | "aria-selected")
        ) && record
            .target()
            .dyn_into::<Element>()
            .is_ok_and(|item| self.owns_stop(&item))
    }

    fn update_children(&self) {
        let mut observed = self.children.borrow_mut();
        observed.retain(|(element, _)| element.parent_element().as_ref() == Some(&self.strip));
        let children = std::iter::successors(
            self.strip.first_element_child(),
            Element::next_element_sibling,
        );
        for child in children {
            if !observed.iter().any(|(element, _)| element == &child)
                && let Some(subscription) =
                    observe_resize(&child, self.resize_callback.clone(), false)
            {
                observed.push((child, subscription));
            }
        }
    }

    fn measure(&self) {
        self.update_children();
        let focus = self
            .strip
            .owner_document()
            .and_then(|document| document.active_element())
            .filter(|item| self.owns_stop(item));
        let selection = self
            .strip
            .query_selector_all(SELECTED)
            .ok()
            .and_then(|nodes| {
                (0..nodes.length())
                    .filter_map(|index| nodes.item(index))
                    .map(JsCast::unchecked_into::<Element>)
                    .find(|item| self.owns_stop(item))
            });
        let width = self.strip.client_width();
        let content_width = self.strip.scroll_width();
        let style = self.view.get_computed_style(&self.strip).ok().flatten();
        let inset = pixels(style.as_ref(), "scroll-padding-left");
        // Keep a wide focused tab's outline clear of the fades.
        let can_fade = focus
            .as_ref()
            .is_none_or(|item| rect(item).width() + 2.0 * inset <= f64::from(width));
        self.can_fade.set(can_fade);
        let has_selection_mutation = self.selection_changed.replace(false);
        let previous = self.previous.borrow();
        let has_new_focus = focus.is_some()
            && previous.as_ref().and_then(|old| old.focus.as_ref()) != focus.as_ref();
        let has_new_selection = has_selection_mutation
            || previous.as_ref().and_then(|old| old.selection.as_ref()) != selection.as_ref();
        let has_resized = previous
            .as_ref()
            .is_none_or(|old| old.width != width || old.content_width != content_width);
        drop(previous);
        let target = if has_new_selection {
            selection.as_ref().or(focus.as_ref())
        } else {
            focus.as_ref().or(selection.as_ref())
        };
        let is_rtl = is_rtl(style.as_ref());
        if let Some(target) = target
            && content_width > width
            && (has_new_focus || has_new_selection || has_resized)
        {
            let left = pixels(style.as_ref(), "padding-left");
            let right = pixels(style.as_ref(), "padding-right");
            let (left, right) = if can_fade {
                (left.max(inset), right.max(inset))
            } else {
                (left, right)
            };
            self.reveal(target, left, right, is_rtl);
        }
        self.previous.replace(Some(Measurement {
            focus,
            selection,
            width,
            content_width,
        }));
        self.set_fades(is_rtl);
    }

    fn update_fades(&self) {
        let style = self.view.get_computed_style(&self.strip).ok().flatten();
        self.set_fades(is_rtl(style.as_ref()));
    }

    fn set_fades(&self, is_rtl: bool) {
        let extent = f64::from(self.strip.scroll_width() - self.strip.client_width());
        let offset = self.strip.unchecked_ref::<ScrollElement>().scroll_left();
        // RTL scrollLeft is negative; elastic overscroll must not show a stale fade.
        let offset = (if is_rtl { -offset } else { offset }).max(0.0).min(extent);
        let has_start = offset > 1.0;
        let has_end = offset < extent - 1.0;
        let (left, right) = if is_rtl {
            (has_end, has_start)
        } else {
            (has_start, has_end)
        };
        let _ = self
            .strip
            .toggle_attribute_with_force(LEFT_FADE, self.can_fade.get() && left);
        let _ = self
            .strip
            .toggle_attribute_with_force(RIGHT_FADE, self.can_fade.get() && right);
    }

    fn reveal(&self, item: &Element, left_inset: f64, right_inset: f64, is_rtl: bool) {
        let bounds = rect(item);
        let left = rect(&self.strip).left() + f64::from(self.strip.client_left());
        let width = f64::from(self.strip.client_width());
        let past_left = bounds.left() - (left + left_inset);
        let past_right = bounds.right() - (left + width - right_inset);
        let delta = if bounds.width() > width - left_inset - right_inset {
            // When the tab cannot fit, show its reading start.
            if is_rtl { past_right } else { past_left }
        } else if past_left < 0.0 {
            past_left
        } else {
            past_right.max(0.0)
        };
        if delta != 0.0 {
            self.scroll_by(delta, ScrollBehavior::Instant);
        }
    }

    fn scroll_button(&self, event: &Event) -> Option<Element> {
        event
            .target()?
            .dyn_into::<Element>()
            .ok()?
            .closest(".astryx-tab-scroll-button")
            .ok()?
            .filter(|button| button.parent_element().as_ref() == Some(&self.root))
    }

    fn scroll_page(&self, event: &Event) {
        let Some(button) = self.scroll_button(event) else {
            return;
        };
        let direction = if button.get_attribute("data-scroll-edge").as_deref() == Some("left") {
            -1.0
        } else {
            1.0
        };
        let reduces_motion = self
            .view
            .match_media(REDUCED_MOTION)
            .ok()
            .flatten()
            .is_some_and(|query| query.matches());
        let behavior = if reduces_motion {
            ScrollBehavior::Instant
        } else {
            ScrollBehavior::Smooth
        };
        self.scroll_by(
            direction * f64::from(self.strip.client_width()) * 0.8,
            behavior,
        );
    }

    fn scroll_by(&self, offset: f64, behavior: ScrollBehavior) {
        let behavior = match behavior {
            ScrollBehavior::Instant => "instant",
            ScrollBehavior::Smooth => "smooth",
        };
        let options = Object::new();
        let _ = Reflect::set(&options, &"left".into(), &offset.into());
        let _ = Reflect::set(&options, &"behavior".into(), &behavior.into());
        let _ = self
            .strip
            .unchecked_ref::<ScrollElement>()
            .scroll_by(&options);
    }
}

impl Drop for ScrollState {
    fn drop(&mut self) {
        if let Some(frame) = self.frame.take() {
            let _ = self.view.cancel_animation_frame(frame);
        }
        let _ = self.strip.remove_attribute(LEFT_FADE);
        let _ = self.strip.remove_attribute(RIGHT_FADE);
    }
}

enum ScrollBehavior {
    Instant,
    Smooth,
}

fn rect(element: &Element) -> BoxRect {
    element.unchecked_ref::<ScrollElement>().rect()
}

fn is_rtl(style: Option<&CssStyleDeclaration>) -> bool {
    style
        .and_then(|style| style.get_property_value("direction").ok())
        .as_deref()
        == Some("rtl")
}

fn pixels(style: Option<&CssStyleDeclaration>, property: &str) -> f64 {
    style
        .and_then(|style| style.get_property_value(property).ok())
        .and_then(|value| {
            let value = value.trim();
            value
                .strip_suffix("px")
                .or_else(|| value.strip_suffix('%'))
                .unwrap_or(value)
                .parse::<f64>()
                .ok()
        })
        .unwrap_or(0.0)
}
