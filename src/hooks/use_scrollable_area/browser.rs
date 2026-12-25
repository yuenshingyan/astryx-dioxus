use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{CssStyleDeclaration, Document, Element, EventTarget, HtmlElement, Node, Window};

use super::geometry::{AxisMapping, logical_axes, logical_state, overflow_policy};
use super::standalone::Measurement;
use super::{Config, ScrollableAreaState};
use crate::hooks::scroll_keyboard_delegation::ScrollKeyboardDelegation;
use crate::hooks::scroll_owner_registry::ScrollOwnerRegistration;
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::node_type::is_shadow_root;
use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};

#[wasm_bindgen]
extern "C" {
    type MutationObserver;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Node, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);

    type MutationRecord;

    #[wasm_bindgen(method, getter, structural)]
    fn target(this: &MutationRecord) -> Node;

    #[wasm_bindgen(method, getter, structural, js_name = "type")]
    fn kind(this: &MutationRecord) -> String;

    #[wasm_bindgen(extends = Element, js_name = Element)]
    type ScrollElement;

    // Unlike the stable integer web-sys getters, these preserve subpixel offsets.
    #[wasm_bindgen(method, getter, structural, js_name = scrollLeft)]
    fn precise_scroll_left(this: &ScrollElement) -> f64;

    #[wasm_bindgen(method, getter, structural, js_name = scrollTop)]
    fn precise_scroll_top(this: &ScrollElement) -> f64;
}

pub(super) enum Integration {
    Component,
    Standalone(Signal<Measurement>),
}

impl Integration {
    fn is_standalone(&self) -> bool {
        matches!(self, Self::Standalone(_))
    }
}

pub(super) struct Controller(Rc<ScrollArea>);

impl Controller {
    pub(super) fn attach(
        viewport: &Element,
        id: &str,
        config: Config,
        kind: Integration,
    ) -> Option<Self> {
        let document = viewport.owner_document()?;
        let view = document.default_view()?;
        let content = if kind.is_standalone() {
            let nodes = viewport.query_selector_all("[data-scroll-content]").ok()?;
            (0..nodes.length())
                .filter_map(|index| nodes.item(index))
                .map(JsCast::unchecked_into::<Element>)
                .find(|node| node.get_attribute("data-scroll-content").as_deref() == Some(id))
        } else {
            viewport
                .query_selector(":scope > [data-scroll-content]")
                .ok()?
        }?;
        let owner = Rc::new_cyclic(|weak: &Weak<ScrollArea>| {
            let measure = weak.clone();
            ScrollArea {
                view,
                document,
                viewport: viewport.clone(),
                content,
                kind,
                config: RefCell::new(config),
                subscriptions: RefCell::new(None),
                frame: Cell::new(None),
                measure_frame: Closure::own_aborting(move || {
                    if let Some(owner) = measure.upgrade() {
                        owner.frame.set(None);
                        owner.measure();
                    }
                }),
                mapping: Cell::new(None),
                can_scroll: Cell::new([false; 2]),
                applied_overflow: Cell::new(["clip"; 2]),
                previous_report: Cell::new(None),
                registration: RefCell::new(ScrollOwnerRegistration::new(viewport)),
                delegation: RefCell::new(None),
            }
        });
        *owner.subscriptions.borrow_mut() = Some(owner.subscribe());
        owner.report(Measurement::default());
        owner.measure();
        Some(Self(owner))
    }

    pub(super) fn update(&self, config: Config) {
        *self.0.config.borrow_mut() = config;
        self.0.schedule();
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.0.stop();
    }
}

struct Subscriptions {
    _resize: Option<ResizeObservation>,
    _mutations: Option<Mutations>,
    _listeners: Vec<InputSubscription>,
}

struct ScrollArea {
    view: Window,
    document: Document,
    viewport: Element,
    content: Element,
    kind: Integration,
    config: RefCell<Config>,
    subscriptions: RefCell<Option<Subscriptions>>,
    frame: Cell<Option<i32>>,
    measure_frame: Closure<dyn Fn()>,
    mapping: Cell<Option<[AxisMapping; 2]>>,
    can_scroll: Cell<[bool; 2]>,
    applied_overflow: Cell<[&'static str; 2]>,
    previous_report: Cell<Option<Measurement>>,
    registration: RefCell<Option<ScrollOwnerRegistration>>,
    delegation: RefCell<Option<ScrollKeyboardDelegation>>,
}

impl ScrollArea {
    fn subscribe(self: &Rc<Self>) -> Subscriptions {
        let owner = Rc::downgrade(self);
        let resize = ResizeObservation::new(&self.view, move |_| {
            if let Some(owner) = owner.upgrade() {
                owner.schedule();
            }
        });
        if let Some(resize) = &resize {
            resize.observe(&self.viewport, ResizeBox::Content);
            resize.observe(&self.content, ResizeBox::Content);
        }
        let owner = Rc::downgrade(self);
        let mutations = Mutations::new(&self.view, &self.viewport, &self.content, move |records| {
            if let Some(owner) = owner.upgrade() {
                owner.mutated(&records);
            }
        });
        let mut listeners: Vec<_> = [
            (self.viewport.as_ref(), "scroll", false),
            (self.viewport.as_ref(), "focusout", false),
            (self.viewport.as_ref(), "load", true),
            (self.viewport.as_ref(), "transitionend", false),
            (self.viewport.as_ref(), "animationend", false),
            (self.view.as_ref(), "resize", false),
        ]
        .into_iter()
        .filter_map(|(target, name, is_capture)| self.listen(target, name, is_capture))
        .collect();
        if let Ok(fonts) = Reflect::get(self.document.as_ref(), &"fonts".into())
            && fonts.is_object()
        {
            listeners.extend(self.listen(fonts.unchecked_ref(), "loadingdone", false));
        }
        Subscriptions {
            _resize: resize,
            _mutations: mutations,
            _listeners: listeners,
        }
    }

    fn listen(
        self: &Rc<Self>,
        target: &EventTarget,
        name: &str,
        is_capture: bool,
    ) -> Option<InputSubscription> {
        let owner = Rc::downgrade(self);
        let is_scroll = name == "scroll";
        listen_input(
            target,
            name,
            move |_| {
                if let Some(owner) = owner.upgrade() {
                    if !is_scroll {
                        owner.schedule();
                    } else if owner.frame.get().is_none() {
                        owner.publish();
                    }
                }
                Ok(())
            },
            InputListenerOptions {
                is_capture,
                is_passive: is_scroll,
                ..InputListenerOptions::default()
            },
        )
        .ok()
    }

    fn schedule(&self) {
        if self.subscriptions.borrow().is_some() && self.frame.get().is_none() {
            self.frame.set(
                self.view
                    .request_animation_frame(self.measure_frame.as_js_value().unchecked_ref())
                    .ok(),
            );
        }
    }

    fn stop(&self) {
        if let Some(frame) = self.frame.take() {
            let _ = self.view.cancel_animation_frame(frame);
        }
        self.subscriptions.borrow_mut().take();
        self.delegation.borrow_mut().take();
        self.registration.borrow_mut().take();
    }

    fn check_pair(&self) -> bool {
        let is_connected = self.viewport.is_connected();
        if is_connected && self.viewport.contains(Some(&self.content)) {
            return true;
        }
        if self.kind.is_standalone() && is_connected {
            self.set_overflow(["clip"; 2]);
            self.set_chaining(["auto"; 2]);
        }
        self.report(Measurement {
            keeps_viewport_focus: self.is_focused(),
            ..Measurement::default()
        });
        self.stop();
        false
    }

    fn mutated(&self, records: &Array) {
        if self.check_pair()
            && records.iter().any(|record| {
                let record: MutationRecord = record.unchecked_into();
                record.kind() == "attributes" || self.viewport.contains(Some(&record.target()))
            })
        {
            self.schedule();
        }
    }

    fn measure(&self) {
        if !self.check_pair() {
            return;
        }
        if self.kind.is_standalone() {
            let is_display_contents = self
                .view
                .get_computed_style(&self.content)
                .ok()
                .flatten()
                .is_some_and(|style| property(&style, "display") == "contents");
            if is_display_contents {
                self.set_overflow(["clip"; 2]);
                self.set_chaining(["auto"; 2]);
                self.delegation.borrow_mut().take();
                self.mapping.set(None);
                self.report(Measurement {
                    keeps_viewport_focus: self.is_focused(),
                    ..Measurement::default()
                });
                return;
            }
            self.set_overflow(self.applied_overflow.get());
        }
        if !self.has_size() {
            return;
        }
        let Ok(Some(style)) = self.view.get_computed_style(&self.viewport) else {
            return;
        };
        let config = self.config.borrow();
        let mapping = logical_axes(
            config.axis,
            &property(&style, "writing-mode"),
            property(&style, "direction") == "rtl",
        );
        let overflow = overflow_policy(mapping, self.ranges(), config.has_sticky_boundary);
        drop(config);
        self.mapping.set(Some(mapping));
        let changed = if self.kind.is_standalone() {
            self.set_overflow(overflow);
            self.applied_overflow.replace(overflow) != overflow
        } else {
            let x = set(&self.viewport, "data-overflow-x", Some(overflow[0]));
            let y = set(&self.viewport, "data-overflow-y", Some(overflow[1]));
            x || y
        };
        // A native gutter can change both ranges. Publish from the applied CSS, not the policy.
        let Ok(Some(style)) = self.view.get_computed_style(&self.viewport) else {
            return;
        };
        self.can_scroll
            .set(["overflow-x", "overflow-y"].map(|name| {
                matches!(
                    property(&style, name).as_str(),
                    "auto" | "scroll" | "overlay"
                )
            }));
        self.publish();
        if changed {
            self.schedule();
        }
    }

    fn publish(&self) {
        let Some(mapping) = self.mapping.get().filter(|_| self.has_size()) else {
            return;
        };
        let ranges = self.ranges();
        let viewport = self.viewport.unchecked_ref::<ScrollElement>();
        let offsets = [
            viewport.precise_scroll_left(),
            viewport.precise_scroll_top(),
        ];
        let can_scroll = self.can_scroll.get();
        let config = self.config.borrow();
        let mut chaining = ["auto"; 2];
        let [inline, block] = mapping.map(|axis| {
            let physical = axis.physical.index();
            let state = logical_state(
                axis,
                ranges[physical],
                offsets[physical],
                can_scroll[physical],
            );
            if config.should_contain && state.is_scrollable {
                chaining[physical] = "contain";
            }
            state
        });
        let is_effective = inline.is_scrollable || block.is_scrollable;
        let keeps_viewport_focus = !is_effective && self.is_focused();
        if self.kind.is_standalone() {
            self.set_chaining(chaining);
            let mut delegation = self.delegation.borrow_mut();
            if is_effective && config.should_delegate {
                if delegation.is_none() {
                    *delegation =
                        ScrollKeyboardDelegation::attach(&self.viewport, Some(&self.content));
                }
            } else {
                delegation.take();
            }
        } else {
            for (name, enabled) in [
                ("data-contain-x", chaining[0] == "contain"),
                ("data-contain-y", chaining[1] == "contain"),
                ("data-scrollable-inline", inline.is_scrollable),
                ("data-scrollable-block", block.is_scrollable),
                ("data-scroll-inline-start", inline.at_start),
                ("data-scroll-inline-end", inline.at_end),
                ("data-scroll-block-start", block.at_start),
                ("data-scroll-block-end", block.at_end),
            ] {
                set(&self.viewport, name, enabled.then_some("true"));
            }
            // Table owns its own accessible name.
            if let Some(label) = config.label.as_deref() {
                set(&self.viewport, "aria-label", is_effective.then_some(label));
            }
            let tabindex = if is_effective {
                Some("0")
            } else {
                keeps_viewport_focus.then_some("-1")
            };
            set(&self.viewport, "tabindex", tabindex);
        }
        drop(config);
        self.report(Measurement {
            state: ScrollableAreaState { inline, block },
            keeps_viewport_focus,
        });
    }

    fn report(&self, next: Measurement) {
        if self.previous_report.replace(Some(next)) == Some(next) {
            return;
        }
        if let Some(registration) = self.registration.borrow_mut().as_mut() {
            registration.publish(next.state);
        }
        if let Integration::Standalone(mut report) = self.kind
            && *report.peek() != next
        {
            report.set(next);
        }
    }

    fn has_size(&self) -> bool {
        self.viewport.client_width() != 0 && self.viewport.client_height() != 0
    }

    fn ranges(&self) -> [f64; 2] {
        [
            f64::from(self.viewport.scroll_width() - self.viewport.client_width()),
            f64::from(self.viewport.scroll_height() - self.viewport.client_height()),
        ]
    }

    fn is_focused(&self) -> bool {
        self.document.active_element().as_ref() == Some(&self.viewport)
            || Reflect::get(
                self.viewport.get_root_node().as_ref(),
                &"activeElement".into(),
            )
            .is_ok_and(|element| &element == AsRef::<JsValue>::as_ref(&self.viewport))
    }

    fn set_overflow(&self, [x, y]: [&str; 2]) {
        set_style_pair(
            &self.viewport,
            "overflow",
            x,
            y,
            ["overflow-inline", "overflow-block"],
        );
    }

    fn set_chaining(&self, [x, y]: [&str; 2]) {
        set_style_pair(
            &self.viewport,
            "overscroll-behavior",
            x,
            y,
            ["overscroll-behavior-inline", "overscroll-behavior-block"],
        );
    }
}

struct Mutations {
    observer: MutationObserver,
    _callback: Closure<dyn Fn(Array)>,
}

impl Mutations {
    fn new(
        view: &Window,
        viewport: &Element,
        content: &Element,
        callback: impl Fn(Array) + 'static,
    ) -> Option<Self> {
        let constructor = Reflect::get(view.as_ref(), &"MutationObserver".into())
            .ok()?
            .dyn_into::<Function>()
            .ok()?;
        let callback = Closure::own_aborting(callback);
        let observer = Reflect::construct(&constructor, &Array::of1(callback.as_js_value()))
            .ok()?
            .unchecked_into();
        let observation = Self {
            observer,
            _callback: callback,
        };
        let content_options =
            mutation_options(&["subtree", "childList", "attributes", "characterData"]);
        observation
            .observer
            .observe(content, &content_options)
            .ok()?;
        let child_list = mutation_options(&["childList"]);
        for node in std::iter::successors(content.parent_element(), |node| node.parent_element())
            .take_while(|node| node != viewport)
        {
            observation.observer.observe(&node, &child_list).ok()?;
        }
        let ancestor_options = mutation_options(&["childList", "attributes"]);
        let filter = ["style", "dir", "class", "hidden"]
            .into_iter()
            .map(JsValue::from_str)
            .collect::<Array>();
        let _ = Reflect::set(&ancestor_options, &"attributeFilter".into(), &filter);
        let root: &Node = viewport.as_ref();
        for node in std::iter::successors(Some(root.clone()), |node| {
            node.parent_node().or_else(|| {
                is_shadow_root(node.as_ref())
                    .then(|| {
                        Reflect::get(node.as_ref(), &"host".into())
                            .ok()
                            .map(JsCast::unchecked_into)
                    })
                    .flatten()
            })
        }) {
            observation
                .observer
                .observe(&node, &ancestor_options)
                .ok()?;
        }
        Some(observation)
    }
}

impl Drop for Mutations {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn mutation_options(names: &[&str]) -> Object {
    let options = Object::new();
    for &name in names {
        let _ = Reflect::set(&options, &name.into(), &JsValue::TRUE);
    }
    options
}

fn set(node: &Element, name: &str, value: Option<&str>) -> bool {
    if node.get_attribute(name).as_deref() == value {
        return false;
    }
    match value {
        Some(value) => node.set_attribute(name, value),
        None => node.remove_attribute(name),
    }
    .is_ok()
}

fn property(style: &CssStyleDeclaration, name: &str) -> String {
    style.get_property_value(name).unwrap_or_default()
}

fn set_style_pair(node: &Element, name: &str, x: &str, y: &str, logical_conflicts: [&str; 2]) {
    // Read the browser CSSOM instead of splitting the style attribute: unrelated
    // declarations (including custom properties containing semicolons) stay intact.
    let style = node.unchecked_ref::<HtmlElement>().style();
    for conflict in logical_conflicts {
        let _ = style.remove_property(conflict);
    }
    let pair;
    let value = if x == y {
        x
    } else {
        pair = format!("{x} {y}");
        &pair
    };
    if property(&style, name) != value || !style.get_property_priority(name).is_empty() {
        let _ = style.set_property(name, value);
    }
}
