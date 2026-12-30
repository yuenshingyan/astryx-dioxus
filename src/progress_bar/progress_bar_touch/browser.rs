use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{
    Element as DomElement, Event as DomEvent, EventTarget, HtmlElement, MediaQueryList, Window,
};

use super::{MotionConfig, ProgressBarMotionMode};
use crate::motion::role_value::RoleKind;
use crate::motion::role_value::browser::{format_role_value, get};
use crate::motion::theme_timing::read_theme_timing_tokens;
use crate::motion::uikit::progress_bar::{
    MINIMUM_FILL_HEIGHTS, REDUCED_MOTION_PULSE_FLOOR, REDUCED_MOTION_PULSE_MS,
};
use crate::motion::uikit::timing::timing;
use crate::utils::shared_resize_observer::{
    ResizeNotification, ResizeSubscription, observe_resize,
};
use crate::utils::touch_queries::TOUCH_QUERY;

// ProgressBar's CSS track is 8px tall, not the measured UIKit height.
const TRACK_HEIGHT_PX: u32 = 8;
const MINIMUM_FILL_PX: u32 = TRACK_HEIGHT_PX * MINIMUM_FILL_HEIGHTS;
const PLACEMENT: &str = "data-placement";
const DIRECTION: &str = "data-astryx-progress-bar-direction";
const DRAWN: &str = "--_progress-bar-drawn";

#[wasm_bindgen]
extern "C" {
    type MutationObserver;
    #[wasm_bindgen(constructor, catch)]
    fn new(callback: &Function) -> Result<MutationObserver, JsValue>;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(
        this: &MutationObserver,
        target: &DomElement,
        options: &Object,
    ) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);

    #[wasm_bindgen(extends = DomElement)]
    type FillElement;
    #[wasm_bindgen(method, structural, catch, js_name = animate)]
    fn animate(
        this: &FillElement,
        frames: &Object,
        options: &Object,
    ) -> Result<NativeAnimation, JsValue>;

    type LegacyMediaQueryList;
    #[wasm_bindgen(method, structural, catch, js_name = addListener)]
    fn add_legacy_listener(this: &LegacyMediaQueryList, callback: &Function)
    -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural, catch, js_name = removeListener)]
    fn remove_legacy_listener(
        this: &LegacyMediaQueryList,
        callback: &Function,
    ) -> Result<(), JsValue>;

    #[wasm_bindgen(extends = EventTarget)]
    type NativeAnimation;
    #[wasm_bindgen(method, structural)]
    fn cancel(this: &NativeAnimation);
}

pub(super) fn use_motion(config: MotionConfig) -> EventHandler<MountedEvent> {
    let binding = use_hook(|| Rc::new(RefCell::new(None::<Rc<Motion>>)));
    let cleanup = binding.clone();
    use_drop(move || drop(cleanup.take()));
    let update = binding.clone();
    use_effect(use_reactive(&config, move |config| {
        if let Some(motion) = update.borrow().as_ref() {
            motion.reconcile(config);
        }
    }));
    EventHandler::new(move |event: MountedEvent| {
        drop(binding.take());
        if let Some(root) = event
            .data()
            .downcast::<DomElement>()
            .and_then(|root| root.dyn_ref::<HtmlElement>())
        {
            binding.replace(Motion::attach(root, config));
        }
    })
}

struct Motion {
    root: HtmlElement,
    view: Window,
    region: RefCell<Option<Region>>,
    config: Cell<MotionConfig>,
    animation: RefCell<Option<Animation>>,
    preferences: [Option<MediaQueryList>; 3],
    preference_listeners: RefCell<Vec<PreferenceListener>>,
    document_observer: RefCell<Option<Observation>>,
    mark_observer: RefCell<Option<Observation>>,
    resize: RefCell<Option<ResizeSubscription>>,
    track_width: Cell<f64>,
    is_disposed: Cell<bool>,
    owned: RefCell<OwnedDom>,
}

#[derive(Clone, PartialEq)]
struct Region {
    track: DomElement,
    fill: DomElement,
}

impl Motion {
    fn attach(root: &HtmlElement, config: MotionConfig) -> Option<Rc<Self>> {
        let document = root.owner_document()?;
        let view = document.default_view()?;
        let preferences = [
            TOUCH_QUERY,
            "(prefers-reduced-motion: reduce)",
            "(forced-colors: active)",
        ]
        .map(|query| view.match_media(query).ok().flatten());
        let motion = Rc::new(Self {
            root: root.clone(),
            view,
            region: RefCell::new(None),
            config: Cell::new(config),
            animation: RefCell::default(),
            preferences,
            preference_listeners: RefCell::default(),
            document_observer: RefCell::default(),
            mark_observer: RefCell::default(),
            resize: RefCell::default(),
            track_width: Cell::new(0.0),
            is_disposed: Cell::new(false),
            owned: RefCell::default(),
        });
        let weak = Rc::downgrade(&motion);
        motion.document_observer.replace(Observation::attach(
            &document.document_element()?,
            &["dir"],
            move |records| {
                if let Some(motion) = weak.upgrade() {
                    if !motion.root.is_connected() {
                        motion.dispose();
                        return;
                    }
                    motion.owned.borrow_mut().placements.retain(|(mark, _)| {
                        mark.is_connected() && motion.root.contains(Some(mark))
                    });
                    if records.iter().any(|record| {
                        field(&record, "type").as_string().as_deref() == Some("attributes")
                    }) {
                        motion.sync_direction();
                    }
                }
            },
        ));
        motion.reconcile(config);
        Some(motion)
    }

    fn own(&self, selector: &str) -> Vec<DomElement> {
        self.root
            .query_selector_all(selector)
            .ok()
            .into_iter()
            .flat_map(|nodes| {
                (0..nodes.length())
                    .filter_map(move |index| nodes.item(index)?.dyn_into::<DomElement>().ok())
            })
            .filter(|node| {
                node.closest(".astryx-progress-bar").ok().flatten().as_ref()
                    == Some(self.root.as_ref())
            })
            .collect()
    }

    fn reconcile(self: &Rc<Self>, next: MotionConfig) {
        if self.is_disposed.get() {
            return;
        }
        let Some(region) = self
            .own(".astryx-progress-bar-track")
            .into_iter()
            .next()
            .zip(self.own(".astryx-progress-bar-fill").into_iter().next())
            .map(|(track, fill)| Region { track, fill })
        else {
            self.clear_mode();
            self.region.take();
            return;
        };
        let previous = self.config.replace(next);
        let has_mode_changed =
            previous.mode != next.mode || self.region.borrow().as_ref() != Some(&region);
        let has_value_changed = previous.percentage != next.percentage;
        if has_mode_changed {
            self.clear_mode();
            self.owned.borrow_mut().restore_placements();
        }
        let from = if !has_mode_changed
            && has_value_changed
            && next.mode == ProgressBarMotionMode::Determinate
        {
            // Restore the previous endpoint before sampling a possibly still
            // running effect. The renderer has already committed the new model.
            self.sync_direction();
            self.property(DRAWN, &format!("{}%", previous.percentage));
            let from = self.computed(&region.fill, "transform");
            self.animation.take();
            from
        } else {
            None
        };
        self.region.replace(Some(region.clone()));
        self.attribute("data-astryx-progress-bar-motion", "active");
        self.sync_fields();
        self.sync_resize();
        if has_mode_changed && next.mode == ProgressBarMotionMode::Determinate {
            let listeners = self
                .preferences
                .iter()
                .flatten()
                .filter_map(|query| {
                    let weak = Rc::downgrade(self);
                    PreferenceListener::attach(query, move |_| {
                        if let Some(motion) = weak.upgrade() {
                            motion.animation.take();
                            motion.sync_fields();
                            motion.sync_resize();
                        }
                    })
                })
                .collect();
            self.preference_listeners.replace(listeners);
        }
        if let Some(from) = from
            && !matches(&self.preferences[1])
            && !matches(&self.preferences[2])
            && let Some(to) = self.computed(&region.fill, "transform")
            && from != to
        {
            self.retarget(&region.fill, &from, &to);
        }
    }

    fn retarget(self: &Rc<Self>, fill: &DomElement, from: &str, to: &str) {
        let timing = read_theme_timing_tokens(fill, "--duration-medium", "--ease-standard", None);
        if timing.duration_ms <= 0.0 {
            return;
        }
        let frames = Object::new();
        let options = Object::new();
        let _ = Reflect::set(
            &frames,
            &"transform".into(),
            &Array::of2(&from.into(), &to.into()),
        );
        let _ = Reflect::set(&options, &"duration".into(), &timing.duration_ms.into());
        let _ = Reflect::set(&options, &"easing".into(), &timing.easing.into());
        let Ok(native) = fill
            .unchecked_ref::<FillElement>()
            .animate(&frames, &options)
        else {
            return;
        };
        let weak = Rc::downgrade(self);
        let finish = Listener::attach(&native, "finish", move |event| {
            if let Some(motion) = weak.upgrade() {
                let is_current = motion.animation.borrow().as_ref().is_some_and(|animation| {
                    event.target().as_ref() == Some(animation.native.as_ref())
                });
                if is_current {
                    motion.animation.take();
                }
            }
        });
        self.animation.replace(Some(Animation { native, finish }));
    }

    fn computed(&self, node: &DomElement, property: &str) -> Option<String> {
        self.view
            .get_computed_style(node)
            .ok()
            .flatten()?
            .get_property_value(property)
            .ok()
    }

    fn sync_direction(&self) {
        let region = self.region.borrow();
        let Some(region) = region.as_ref() else {
            return;
        };
        let direction = if self.computed(&region.track, "direction").as_deref() == Some("rtl") {
            "rtl"
        } else {
            "ltr"
        };
        if self.root.get_attribute(DIRECTION).as_deref() != Some(direction) {
            self.animation.take();
            self.attribute(DIRECTION, direction);
        }
    }

    fn sync_fields(&self) {
        self.sync_direction();
        let percentage = self.config.get().percentage;
        self.attribute(
            "data-astryx-progress-bar-empty",
            if percentage == 0.0 { "true" } else { "false" },
        );
        self.property(DRAWN, &format!("{percentage}%"));
        self.property("--_progress-bar-min", &format!("{MINIMUM_FILL_PX}px"));
        self.property(
            "--_progress-bar-pulse",
            &format!("{REDUCED_MOTION_PULSE_MS}ms"),
        );
        self.property(
            "--_progress-bar-pulse-floor",
            &REDUCED_MOTION_PULSE_FLOOR.to_string(),
        );
        match pulse_curve() {
            Ok(curve) => self.property("--_progress-bar-pulse-curve", &curve),
            Err(error) => web_sys::console::error_2(
                &JsValue::from_str("ProgressBar pulse curve could not be resolved"),
                &error,
            ),
        }
    }

    fn sync_resize(self: &Rc<Self>) {
        let config = self.config.get();
        if config.mode != ProgressBarMotionMode::Determinate
            || !config.has_marks
            || !matches(&self.preferences[0])
        {
            self.resize.take();
            self.mark_observer.take();
            self.track_width.set(0.0);
            if !config.has_marks {
                self.owned.borrow_mut().restore_placements();
            }
        } else if self.resize.borrow().is_none()
            && let Some(region) = self.region.borrow().as_ref()
        {
            let weak = Rc::downgrade(self);
            let track = region.track.clone();
            let measured = track.clone();
            let subscription = observe_resize(
                &track,
                Rc::new(move |notice| {
                    if let Some(motion) = weak
                        .upgrade()
                        .filter(|motion| !motion.is_disposed.get() && measured.is_connected())
                    {
                        let width = match notice {
                            ResizeNotification::Layout(entry) => Some(entry.content_rect().width()),
                            ResizeNotification::Initial(_)
                            | ResizeNotification::AlreadyObserved => motion
                                .computed(&measured, "width")
                                .and_then(|width| width.strip_suffix("px")?.parse().ok()),
                        };
                        if let Some(width) = width {
                            motion.track_width.set(width);
                            motion.sync_marks();
                        }
                    }
                }),
                false,
            );
            self.resize.replace(subscription);
            let weak = Rc::downgrade(self);
            self.mark_observer.replace(Observation::attach(
                &self.root,
                &["data-astryx-mark-percent", PLACEMENT],
                move |_| {
                    if let Some(motion) = weak.upgrade() {
                        motion.sync_marks();
                    }
                },
            ));
        }
        self.sync_marks();
    }

    fn sync_marks(&self) {
        let config = self.config.get();
        if config.mode != ProgressBarMotionMode::Determinate || !config.has_marks {
            return;
        }
        let width = self.track_width.get();
        let drawn = if matches(&self.preferences[0]) && config.percentage > 0.0 && width > 0.0 {
            config
                .percentage
                .max(f64::from(MINIMUM_FILL_PX) / width * 100.0)
                .min(100.0)
        } else {
            config.percentage
        };
        let marks = self.own(".astryx-progress-bar-mark");
        let mut owned = self.owned.borrow_mut();
        owned.placements.retain(|(mark, _)| marks.contains(mark));
        for mark in marks {
            let Some(percentage) = mark
                .get_attribute("data-astryx-mark-percent")
                .and_then(|value| value.trim().parse::<f64>().ok())
                .filter(|value| value.is_finite())
            else {
                continue;
            };
            let placement = if config.percentage > 0.0 && percentage.clamp(0.0, 100.0) <= drawn {
                "fill"
            } else {
                "track"
            };
            owned.place(mark, placement);
        }
    }

    fn attribute(&self, name: &'static str, value: &str) {
        let current = self.root.get_attribute(name);
        let mut owned = self.owned.borrow_mut();
        let entry = owned
            .attributes
            .entry(name)
            .or_insert_with(|| AttributeValue::new(current.clone()));
        value.clone_into(&mut entry.last);
        if current.as_deref() != Some(value) {
            let _ = self.root.set_attribute(name, value);
        }
    }

    fn property(&self, name: &'static str, value: &str) {
        let style = self.root.style();
        let current = style.get_property_value(name).unwrap_or_default();
        let mut owned = self.owned.borrow_mut();
        let entry = owned
            .properties
            .entry(name)
            .or_insert_with(|| PropertyValue {
                original: current.clone(),
                priority: style.get_property_priority(name),
                last: String::new(),
            });
        value.clone_into(&mut entry.last);
        if current != value {
            let _ = style.set_property(name, value);
        }
    }

    fn clear_mode(&self) {
        self.animation.take();
        self.resize.take();
        self.mark_observer.take();
        self.preference_listeners.borrow_mut().clear();
        self.track_width.set(0.0);
    }

    fn dispose(&self) {
        if self.is_disposed.replace(true) {
            return;
        }
        self.clear_mode();
        self.document_observer.take();
        self.owned.borrow_mut().restore(&self.root);
    }
}

impl Drop for Motion {
    fn drop(&mut self) {
        self.dispose();
    }
}

fn matches(query: &Option<MediaQueryList>) -> bool {
    query.as_ref().is_some_and(MediaQueryList::matches)
}

#[derive(Default)]
struct OwnedDom {
    attributes: HashMap<&'static str, AttributeValue>,
    properties: HashMap<&'static str, PropertyValue>,
    placements: Vec<(DomElement, AttributeValue)>,
}

struct AttributeValue {
    original: Option<String>,
    last: String,
}

impl AttributeValue {
    fn new(original: Option<String>) -> Self {
        Self {
            original,
            last: String::new(),
        }
    }
    fn restore(self, node: &DomElement, name: &str) {
        if node.get_attribute(name).as_deref() == Some(&self.last) {
            if let Some(original) = self.original {
                let _ = node.set_attribute(name, &original);
            } else {
                let _ = node.remove_attribute(name);
            }
        }
    }
}

struct PropertyValue {
    original: String,
    priority: String,
    last: String,
}

impl OwnedDom {
    fn place(&mut self, mark: DomElement, placement: &str) {
        let current = mark.get_attribute(PLACEMENT);
        if let Some((_, entry)) = self.placements.iter_mut().find(|(saved, _)| *saved == mark) {
            placement.clone_into(&mut entry.last);
        } else {
            self.placements.push((
                mark.clone(),
                AttributeValue {
                    original: current.clone(),
                    last: placement.to_owned(),
                },
            ));
        }
        if current.as_deref() != Some(placement) {
            let _ = mark.set_attribute(PLACEMENT, placement);
        }
    }

    fn restore_placements(&mut self) {
        for (mark, entry) in self.placements.drain(..) {
            entry.restore(&mark, PLACEMENT);
        }
    }

    fn restore(&mut self, root: &HtmlElement) {
        self.restore_placements();
        for (name, entry) in self.attributes.drain() {
            entry.restore(root, name);
        }
        let style = root.style();
        for (name, entry) in self.properties.drain() {
            if style
                .get_property_value(name)
                .is_ok_and(|current| current == entry.last)
            {
                if entry.original.is_empty() {
                    let _ = style.remove_property(name);
                } else {
                    let _ =
                        style.set_property_with_priority(name, &entry.original, &entry.priority);
                }
            }
        }
    }
}

struct Animation {
    native: NativeAnimation,
    finish: Option<Listener>,
}
impl Drop for Animation {
    fn drop(&mut self) {
        self.finish.take();
        self.native.cancel();
    }
}

struct Listener {
    target: EventTarget,
    name: &'static str,
    callback: Closure<dyn FnMut(DomEvent)>,
}
impl Listener {
    fn attach(
        target: &EventTarget,
        name: &'static str,
        callback: impl FnMut(DomEvent) + 'static,
    ) -> Option<Self> {
        let callback = Closure::own_aborting(callback);
        target
            .add_event_listener_with_callback(name, callback.as_ref().unchecked_ref())
            .ok()?;
        Some(Self {
            target: target.clone(),
            name,
            callback,
        })
    }
}
impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self
            .target
            .remove_event_listener_with_callback(self.name, self.callback.as_ref().unchecked_ref());
    }
}

enum PreferenceListener {
    Change {
        _listener: Listener,
    },
    Legacy {
        query: MediaQueryList,
        callback: Closure<dyn FnMut(DomEvent)>,
    },
}

impl PreferenceListener {
    fn attach(query: &MediaQueryList, callback: impl FnMut(DomEvent) + 'static) -> Option<Self> {
        let callback = Closure::<dyn FnMut(DomEvent)>::own_aborting(callback);
        let function = callback.as_ref().unchecked_ref();
        if query
            .add_event_listener_with_callback("change", function)
            .is_ok()
        {
            return Some(Self::Change {
                _listener: Listener {
                    target: EventTarget::from(query.clone()),
                    name: "change",
                    callback,
                },
            });
        }
        query
            .unchecked_ref::<LegacyMediaQueryList>()
            .add_legacy_listener(function)
            .ok()?;
        Some(Self::Legacy {
            query: query.clone(),
            callback,
        })
    }
}

impl Drop for PreferenceListener {
    fn drop(&mut self) {
        if let Self::Legacy { query, callback } = self {
            let _ = query
                .unchecked_ref::<LegacyMediaQueryList>()
                .remove_legacy_listener(callback.as_ref().unchecked_ref());
        }
    }
}

struct Observation {
    observer: MutationObserver,
    _callback: Closure<dyn FnMut(Array)>,
}
impl Observation {
    fn attach(
        target: &DomElement,
        names: &[&str],
        callback: impl FnMut(Array) + 'static,
    ) -> Option<Self> {
        let callback = Closure::own_aborting(callback);
        let observer = MutationObserver::new(callback.as_ref().unchecked_ref()).ok()?;
        let options = Object::new();
        for key in ["subtree", "childList", "attributes"] {
            Reflect::set(&options, &key.into(), &true.into()).ok()?;
        }
        let filter = names
            .iter()
            .copied()
            .map(JsValue::from_str)
            .collect::<Array>();
        Reflect::set(&options, &"attributeFilter".into(), &filter).ok()?;
        observer.observe(target, &options).ok()?;
        Some(Self {
            observer,
            _callback: callback,
        })
    }
}
impl Drop for Observation {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn pulse_curve() -> Result<String, JsValue> {
    // This is the source's indeterminate pulse, not the prohibited measured fill clock.
    let table = timing().map_err(|error| JsValue::from_str(&error.to_string()))?;
    let curves = get(table.as_ref(), "curves")?;
    let curve = get(&curves, "move")?;
    format_role_value(RoleKind::Curve, &curve)
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

fn field(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}
