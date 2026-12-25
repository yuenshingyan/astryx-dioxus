// Shared, document-scoped press painting and gesture routing.
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use wasm_bindgen::JsCast;
use web_sys::{
    Document, Element, Event, EventTarget, FocusEvent, FocusOptions, HtmlElement, KeyboardEvent,
    MediaQueryList, MouseEvent, Node, PointerEvent, Window,
};

use super::PressFeedbackConfig;
use super::native::{
    Bounds, Timer, after_owned_animations, now_ms, number, property, register_strength,
};
use crate::layer::layer_surface_press::{is_layer_surface, layer_surface_owner};
use crate::motion::theme_timing::{TimingFallback, read_theme_timing_tokens};
use crate::private_attributes::layer_root::{closest_layer_root, is_layer_root};
use crate::tooltip::feedback::{FeedbackTooltip, FeedbackTooltipConfig, FeedbackTooltipPolicy};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::shared_mutation_observer::{
    ContentCallback, ContentObservation, observe_content,
};

pub(super) const PRESS_ROOT: &str = "[data-astryx-pressable],.astryx-button,.astryx-link[data-astryx-feedback-id],[data-astryx-container-press=\"true\"]";
const INTERACTIVE: &str = "button,a,input,select,textarea,[role=\"button\"],[role=\"link\"],[role=\"checkbox\"],[role=\"radio\"],[role=\"switch\"],[role=\"tab\"],[role=\"menuitem\"],[role=\"option\"],[role=\"combobox\"],[role=\"listbox\"],[role=\"slider\"],[role=\"spinbutton\"],[data-pressable-container]";
const CONTAINER: &str = "[data-astryx-container-press]";
const ACTION: &str = "[data-astryx-container-action]";
const MARKERS: &[&str] = &[
    "data-astryx-button-id",
    "data-astryx-feedback-id",
    "data-astryx-local-press-id",
];
const LAYER: &str = "dialog:modal,[popover]:popover-open";
const PAN_LIMIT: f64 = 10.0;
const SCROLL_GUARD_MS: f64 = 150.0;
const FLASH_MS: f64 = 100.0;
const CLICK_GUARD_MS: f64 = 500.0;
const HIT_SIZE: f64 = 44.0;

thread_local! {
    static REGISTRIES: RefCell<Vec<Weak<Registry>>> = const { RefCell::new(Vec::new()) };
}

/// Lease for the native shared registry. Caller-specific toggle or activation
/// policy remains in the caller; this adapter owns paint, previews and holds.
pub(crate) struct PressRegistration {
    registry: Rc<Registry>,
    record: Rc<Record>,
}

struct Registry {
    document: Document,
    view: Window,
    records: RefCell<Vec<Weak<Record>>>,
    gesture: RefCell<Option<Gesture>>,
    keyboard: RefCell<Option<KeyboardPress>>,
    mouse: RefCell<Option<MousePress>>,
    suppressed: RefCell<Option<SuppressedClick>>,
    last_scroll: Cell<f64>,
    coarse: Option<MediaQueryList>,
    reduced: Option<MediaQueryList>,
    listeners: RefCell<Vec<InputSubscription>>,
    removal: RefCell<Option<ContentObservation>>,
}

struct Record {
    root: Element,
    config: RefCell<PressFeedbackConfig>,
    tooltip: RefCell<Option<FeedbackTooltip>>,
    is_local: bool,
    should_always_count_focus: bool,
    is_attached: Cell<bool>,
    epoch: Cell<u64>,
    has_touch_press: Cell<bool>,
    timers: RefCell<Vec<Timer>>,
}

struct Gesture {
    pointer_id: i32,
    original: Rc<Record>,
    current: Option<Rc<Record>>,
    native_target: Element,
    start: (f64, f64),
    mode: GestureMode,
    timer: Option<Timer>,
}

enum GestureMode {
    Hint,
    Direct {
        is_scrolling: bool,
    },
    Group {
        owner: Element,
        is_scrolling: bool,
    },
    Cancelled {
        group: Option<Element>,
        is_hint: bool,
    },
}

impl Gesture {
    fn group(&self) -> Option<&Element> {
        match &self.mode {
            GestureMode::Group { owner, .. } => Some(owner),
            GestureMode::Cancelled { group, .. } => group.as_ref(),
            _ => None,
        }
    }

    fn is_scrolling(&self) -> bool {
        match self.mode {
            GestureMode::Direct { is_scrolling } | GestureMode::Group { is_scrolling, .. } => {
                is_scrolling
            }
            _ => false,
        }
    }
}

struct KeyboardPress {
    record: Rc<Record>,
    target: Element,
    key: String,
}
struct MousePress {
    record: Rc<Record>,
    pointer_id: i32,
}
struct SuppressedClick {
    target: Element,
    pointer_id: i32,
    until: f64,
}

#[derive(PartialEq, Eq)]
enum Paint {
    Clear,
    On,
    Fading,
}

pub(crate) fn cancel_registered_press(root: &Element) {
    if let Some(document) = root.owner_document()
        && let Some(registry) = Registry::lookup(&document)
    {
        paint(registry.find(root).as_deref(), Paint::Clear);
    }
}

pub(super) fn find_root(id: &str) -> Option<Element> {
    find_marked(&web_sys::window()?.document()?, id, MARKERS)
}

fn find_marked(document: &Document, id: &str, markers: &[&str]) -> Option<Element> {
    let selector = markers
        .iter()
        .map(|marker| format!("[{marker}]"))
        .collect::<Vec<_>>()
        .join(",");
    let nodes = document.query_selector_all(&selector).ok()?;
    (0..nodes.length())
        .filter_map(|index| nodes.item(index)?.dyn_into::<Element>().ok())
        .find(|node| {
            markers
                .iter()
                .any(|marker| node.get_attribute(marker).as_deref() == Some(id))
        })
}

impl PressRegistration {
    /// Attach an existing DOM element; no ID lookup or caller attribute changes
    /// are necessary for adapters that already own the native element.
    pub(crate) fn attach(
        root: &Element,
        config: PressFeedbackConfig,
        policy: Option<FeedbackTooltipPolicy>,
        should_always_count_focus: bool,
    ) -> Option<Self> {
        let document = root.owner_document()?;
        if let Some(previous_registry) = Registry::lookup(&document)
            && let Some(previous) = previous_registry.find(root)
        {
            previous_registry.remove(&previous, false);
        }
        let is_local = root.has_attribute("data-astryx-local-press-id");
        let tooltip = (!is_local)
            .then(|| {
                FeedbackTooltip::attach(
                    root,
                    tooltip_config(&config, should_always_count_focus),
                    policy,
                )
            })
            .flatten();
        let registry = Registry::get(document)?;
        let record = Rc::new(Record {
            root: root.clone(),
            config: RefCell::new(config),
            tooltip: RefCell::new(tooltip),
            is_local,
            should_always_count_focus,
            is_attached: Cell::new(true),
            epoch: Cell::new(0),
            has_touch_press: Cell::new(false),
            timers: RefCell::default(),
        });
        registry.records.borrow_mut().push(Rc::downgrade(&record));
        Some(Self { registry, record })
    }

    pub(super) fn matches(&self, root: &Element, id: &str) -> bool {
        self.record.is_attached.get()
            && self.record.root == *root
            && self.record.config.borrow().id == id
    }

    pub(crate) fn update(&self, config: PressFeedbackConfig) {
        if self.record.is_local || !self.record.is_attached.get() {
            return;
        }
        let mut saved = self.record.config.borrow_mut();
        if *saved == config {
            return;
        }
        *saved = config.clone();
        drop(saved);
        if let Some(tooltip) = self.record.tooltip.borrow().as_ref() {
            tooltip.update(tooltip_config(
                &config,
                self.record.should_always_count_focus,
            ));
        }
        if !enabled(&self.record) {
            paint(Some(&self.record), Paint::Clear);
            if self
                .registry
                .gesture
                .borrow()
                .as_ref()
                .and_then(|gesture| gesture.current.as_ref())
                .is_some_and(|current| Rc::ptr_eq(current, &self.record))
            {
                self.registry.cancel_gesture();
            }
            if self
                .registry
                .keyboard
                .borrow()
                .as_ref()
                .is_some_and(|keyboard| Rc::ptr_eq(&keyboard.record, &self.record))
            {
                self.registry.cancel_keyboard();
            }
        }
    }

    pub(crate) fn preview(&self) {
        if let Some(tip) = self.record.tooltip.borrow().as_ref() {
            tip.preview();
        }
    }

    pub(crate) fn refresh_focus_within(&self) {
        if let Some(tip) = self.record.tooltip.borrow().as_ref() {
            tip.refresh_focus_within();
        }
    }
    pub(crate) fn show(&self, should_keep_preview: bool) {
        if let Some(tip) = self.record.tooltip.borrow().as_ref() {
            tip.show(should_keep_preview);
        }
    }
    pub(crate) fn hide(&self) {
        if let Some(tip) = self.record.tooltip.borrow().as_ref() {
            tip.hide();
        }
    }
    pub(crate) fn is_pinned(&self) -> bool {
        self.record
            .tooltip
            .borrow()
            .as_ref()
            .is_some_and(FeedbackTooltip::is_pinned)
    }
    pub(crate) fn is_open(&self) -> bool {
        self.record
            .tooltip
            .borrow()
            .as_ref()
            .is_some_and(FeedbackTooltip::is_open)
    }
    pub(crate) fn surface(&self) -> Option<Element> {
        self.record.tooltip.borrow().as_ref()?.surface()
    }
}

impl Drop for PressRegistration {
    fn drop(&mut self) {
        self.registry.remove(&self.record, true);
    }
}

fn tooltip_config(
    config: &PressFeedbackConfig,
    should_always_count_focus: bool,
) -> FeedbackTooltipConfig {
    FeedbackTooltipConfig {
        id: config.id.clone(),
        text: config
            .tooltip
            .clone()
            .filter(|text| !text.trim().is_empty()),
        is_icon_only: config.is_icon_only,
        is_disabled: config.is_disabled,
        should_always_count_focus,
    }
}

fn enabled(record: &Record) -> bool {
    record.is_attached.get()
        && !record.config.borrow().is_disabled
        && !record
            .root
            .matches(":disabled,[aria-disabled=\"true\"],[data-disabled=\"true\"]")
            .unwrap_or(false)
}

fn paint(record: Option<&Record>, state: Paint) {
    let Some(record) = record.filter(|record| record.is_attached.get()) else {
        return;
    };
    if state != Paint::Fading {
        record.epoch.set(record.epoch.get().wrapping_add(1));
    }
    if state == Paint::Clear || !enabled(record) {
        let _ = record.root.remove_attribute("data-astryx-press");
    } else {
        let _ = record.root.set_attribute(
            "data-astryx-press",
            if state == Paint::On { "on" } else { "fading" },
        );
    }
    if is_container(&record.root)
        && let Some(html) = record.root.dyn_ref::<HtmlElement>()
    {
        let style = html.style();
        match state {
            Paint::On => {
                let _ = style.set_property("--_astryx-press-strength", "1");
            }
            Paint::Clear => {
                let _ = style.remove_property("--_astryx-press-strength");
            }
            Paint::Fading => {}
        }
    }
}

fn is_container(root: &Element) -> bool {
    root.has_attribute("data-astryx-container-press")
}
fn is_button(root: &Element) -> bool {
    root.matches(".astryx-button[data-astryx-button-id]")
        .unwrap_or(false)
}
fn is_tracked(root: &Element) -> bool {
    is_button(root) && root.get_attribute("data-astryx-group-track").as_deref() == Some("true")
}
fn group_owner(root: &Element) -> Option<Element> {
    closest(root, "[role=\"group\"],[popover],dialog")
        .filter(|owner| owner.has_attribute("data-astryx-button-group"))
}
fn is_menu(root: &Element) -> bool {
    matches!(
        root.get_attribute("aria-haspopup").as_deref(),
        Some("true" | "menu" | "listbox")
    )
}
fn closest(root: &Element, selector: &str) -> Option<Element> {
    root.closest(selector).ok().flatten()
}
fn element(target: Option<EventTarget>) -> Option<Element> {
    target?.dyn_into().ok()
}
fn scrolls(style: &str) -> bool {
    matches!(style, "auto" | "scroll" | "overlay")
}

fn nested_container_target(target: &Element, root: &Element) -> bool {
    if root
        .query_selector(ACTION)
        .ok()
        .flatten()
        .is_some_and(|action| action.contains(Some(target)))
    {
        return false;
    }
    let mut cursor = Some(target.clone());
    while let Some(node) = cursor.filter(|node| node != root && node.tag_name() != "BODY") {
        if (node.matches(INTERACTIVE).unwrap_or(false)
            && node.get_attribute("aria-readonly").as_deref() != Some("true"))
            || is_layer_surface(&node)
            || is_layer_root(&node)
        {
            return true;
        }
        cursor = node.parent_element();
    }
    false
}

impl Registry {
    fn lookup(document: &Document) -> Option<Rc<Self>> {
        REGISTRIES.with(|registries| {
            registries
                .borrow()
                .iter()
                .filter_map(Weak::upgrade)
                .find(|registry| registry.document == *document)
        })
    }

    fn get(document: Document) -> Option<Rc<Self>> {
        if let Some(registry) = Self::lookup(&document) {
            return Some(registry);
        }
        let view = document.default_view()?;
        register_strength(&view);
        let registry = Rc::new(Self {
            coarse: view.match_media("(pointer: coarse)").ok().flatten(),
            reduced: view
                .match_media("(prefers-reduced-motion: reduce)")
                .ok()
                .flatten(),
            document,
            view,
            records: RefCell::default(),
            gesture: RefCell::default(),
            keyboard: RefCell::default(),
            mouse: RefCell::default(),
            suppressed: RefCell::default(),
            last_scroll: Cell::new(f64::NEG_INFINITY),
            listeners: RefCell::default(),
            removal: RefCell::default(),
        });
        registry.listen()?;
        let weak = Rc::downgrade(&registry);
        *registry.removal.borrow_mut() = observe_content(
            &registry.document,
            ContentCallback::new(move || {
                if let Some(registry) = weak.upgrade() {
                    for record in registry
                        .records()
                        .into_iter()
                        .filter(|record| !record.root.is_connected())
                    {
                        registry.remove(&record, true);
                    }
                }
            }),
        );
        REGISTRIES.with(|registries| {
            let mut registries = registries.borrow_mut();
            registries.retain(|registry| registry.strong_count() > 0);
            registries.push(Rc::downgrade(&registry));
        });
        Some(registry)
    }

    fn is_coarse(&self) -> bool {
        self.coarse.as_ref().is_some_and(MediaQueryList::matches)
    }
    fn records(&self) -> Vec<Rc<Record>> {
        self.records
            .borrow()
            .iter()
            .filter_map(Weak::upgrade)
            .collect()
    }
    fn find(&self, root: &Element) -> Option<Rc<Record>> {
        self.records()
            .into_iter()
            .find(|record| record.root == *root && record.is_attached.get())
    }

    fn is_scrolling(&self, node: &Element) -> bool {
        let mut parent = node.parent_element();
        while let Some(node) = parent {
            if self
                .view
                .get_computed_style(&node)
                .ok()
                .flatten()
                .is_some_and(|css| {
                    (scrolls(&css.get_property_value("overflow-y").unwrap_or_default())
                        && node.scroll_height() > node.client_height())
                        || (scrolls(&css.get_property_value("overflow-x").unwrap_or_default())
                            && node.scroll_width() > node.client_width())
                })
            {
                return true;
            }
            parent = node.parent_element();
        }
        false
    }

    fn hit(&self, x: f64, y: f64, group: Option<&Element>) -> Option<Rc<Record>> {
        let hit = self.document.element_from_point(x as f32, y as f32);
        let direct = hit.as_ref().and_then(|hit| closest(hit, PRESS_ROOT));
        let layer = hit.as_ref().and_then(|hit| closest(hit, LAYER));
        if let Some(record) = direct.as_ref().and_then(|root| self.find(root))
            && let Some(hit) = &hit
        {
            if !is_button(&record.root) {
                return (group.is_none()
                    && !(is_container(&record.root)
                        && nested_container_target(hit, &record.root)))
                .then_some(record);
            }
            if Bounds::read(&record.root).contains(x, y, 0.0, 0.0) {
                return accepted_group(&record.root, group).then_some(record);
            }
        }
        if direct.as_ref().is_some_and(|root| {
            root.has_attribute("data-astryx-pressable") && self.find(root).is_none()
        }) {
            return None;
        }
        if hit
            .as_ref()
            .and_then(|hit| closest(hit, "[data-astryx-status-tooltip-id]"))
            .is_some_and(|dot| self.find(&dot).is_some())
        {
            return None;
        }
        if hit.as_ref().and_then(|hit| closest(hit, "button,a[href],input,select,textarea,[role=\"button\"],[role=\"link\"],[role=\"menuitem\"],[role=\"option\"],[tabindex]"))
            .is_some_and(|foreign| self.find(&foreign).is_none() || !foreign.matches(PRESS_ROOT).unwrap_or(false)) { return None; }
        let records = self.records();
        records
            .iter()
            .find(|record| {
                let root = &record.root;
                if !is_button(root)
                    || !enabled(record)
                    || !accepted_group(root, group)
                    || closest(root, "[inert]").is_some()
                    || closest(root, LAYER) != layer
                {
                    return false;
                }
                if let Some(host) = group_owner(root).filter(|_| is_tracked(root))
                    && !inside_group(&host, x, y)
                {
                    return false;
                }
                if !self
                    .view
                    .get_computed_style(root)
                    .ok()
                    .flatten()
                    .is_some_and(|style| {
                        style.get_property_value("visibility").as_deref() == Ok("visible")
                            && style.get_property_value("pointer-events").as_deref() != Ok("none")
                    })
                {
                    return false;
                }
                let bounds = Bounds::read(root);
                if bounds.width <= 0.0
                    || bounds.height <= 0.0
                    || !bounds.contains(
                        x,
                        y,
                        ((HIT_SIZE - bounds.width) / 2.0).max(0.0),
                        ((HIT_SIZE - bounds.height) / 2.0).max(0.0),
                    )
                {
                    return false;
                }
                let distance = bounds.distance(x, y);
                !records.iter().any(|other| {
                    if other.root == *root
                        || !is_button(&other.root)
                        || !enabled(other)
                        || closest(&other.root, "[inert]").is_some()
                        || closest(&other.root, LAYER) != layer
                    {
                        return false;
                    }
                    let bounds = Bounds::read(&other.root);
                    bounds.width > 0.0 && bounds.height > 0.0 && bounds.distance(x, y) < distance
                })
            })
            .cloned()
    }

    fn later(&self, record: &Rc<Record>, delay: f64, run: impl FnOnce(Rc<Record>) + 'static) {
        let weak = Rc::downgrade(record);
        let timer = Timer::new(&self.view, delay, move || {
            if let Some(record) = weak.upgrade().filter(|record| record.is_attached.get()) {
                run(record);
            }
        });
        let mut timers = record.timers.borrow_mut();
        timers.retain(|timer| !timer.has_run.get());
        timers.extend(timer);
    }

    fn release(self: &Rc<Self>, record: &Rc<Record>) {
        let epoch = record.epoch.get();
        paint(Some(record), Paint::Fading);
        let timing = read_theme_timing_tokens(
            &record.root,
            "--duration-exit",
            "--ease-exit",
            Some(TimingFallback {
                duration: "175ms",
                milliseconds: 175.0,
                missing_duration: Some("var(--duration-fast, 175ms)"),
                easing: "cubic-bezier(0.3, 0, 0.6, 0.6)",
            }),
        );
        let is_local_paint = record.is_local || is_container(&record.root);
        let can_fade_reduced = is_local_paint || record.has_touch_press.get() || self.is_coarse();
        let duration = if self.reduced.as_ref().is_some_and(MediaQueryList::matches) {
            if can_fade_reduced {
                timing.duration_ms.min(200.0)
            } else {
                0.0
            }
        } else {
            timing.duration_ms
        };
        self.later(record, duration, move |record| {
            let root = record.root.clone();
            let weak = Rc::downgrade(&record);
            let finish = move || {
                if let Some(record) = weak.upgrade().filter(|record| record.epoch.get() == epoch) {
                    paint(Some(&record), Paint::Clear);
                }
            };
            if is_local_paint {
                after_owned_animations(&root, finish);
            } else {
                finish();
            }
        });
    }

    fn cancel_keyboard(&self) {
        if let Some(keyboard) = self.keyboard.borrow_mut().take() {
            paint(Some(&keyboard.record), Paint::Clear);
        }
    }

    fn cancel_mouse(&self) {
        if let Some(mouse) = self.mouse.borrow_mut().take() {
            paint(Some(&mouse.record), Paint::Clear);
        }
    }

    fn cancel_gesture(&self) {
        if let Some(gesture) = self.gesture.borrow_mut().take() {
            paint(gesture.current.as_deref(), Paint::Clear);
            if !gesture.original.is_local {
                self.suppress(&gesture);
            }
        }
    }

    fn suppress(&self, gesture: &Gesture) {
        *self.suppressed.borrow_mut() = Some(SuppressedClick {
            target: gesture.group().unwrap_or(&gesture.native_target).clone(),
            pointer_id: gesture.pointer_id,
            until: now_ms(&self.view) + CLICK_GUARD_MS,
        });
    }

    fn clear_local(&self, record: &Rc<Record>) {
        if self
            .gesture
            .borrow()
            .as_ref()
            .is_some_and(|gesture| Rc::ptr_eq(&gesture.original, record))
        {
            self.gesture.borrow_mut().take();
        }
        if self
            .mouse
            .borrow()
            .as_ref()
            .is_some_and(|mouse| Rc::ptr_eq(&mouse.record, record))
        {
            self.cancel_mouse();
        }
        if self
            .keyboard
            .borrow()
            .as_ref()
            .is_some_and(|keyboard| Rc::ptr_eq(&keyboard.record, record))
        {
            self.cancel_keyboard();
        }
        paint(Some(record), Paint::Clear);
    }

    fn clear_local_ancestors(&self, node: Option<&Element>) {
        let mut cursor = node.and_then(|node| node.parent_element());
        while let Some(root) = cursor.and_then(|root| closest(&root, PRESS_ROOT)) {
            if let Some(record) = self.find(&root).filter(|record| record.is_local) {
                self.clear_local(&record);
            }
            cursor = root.parent_element();
        }
    }

    fn clear_nested_containers(&self, target: &Element) {
        let mut visited = Vec::new();
        let mut source = Some(target.clone());
        while let Some(node) = source.filter(|node| !visited.contains(node)) {
            visited.push(node.clone());
            let mut cursor = Some(node.clone());
            while let Some(root) = cursor.and_then(|node| closest(&node, CONTAINER)) {
                if nested_container_target(target, &root)
                    && let Some(record) = self.find(&root)
                {
                    if self.gesture.borrow().as_ref().is_some_and(|gesture| {
                        Rc::ptr_eq(&gesture.original, &record)
                            || gesture
                                .current
                                .as_ref()
                                .is_some_and(|current| Rc::ptr_eq(current, &record))
                    }) && let Some(gesture) = self.gesture.borrow_mut().take()
                    {
                        paint(gesture.current.as_deref(), Paint::Clear);
                    }
                    if self
                        .keyboard
                        .borrow()
                        .as_ref()
                        .is_some_and(|keyboard| Rc::ptr_eq(&keyboard.record, &record))
                    {
                        self.cancel_keyboard();
                    }
                    paint(Some(&record), Paint::Clear);
                }
                cursor = root.parent_element();
            }
            source = closest_layer_root(&node).and_then(|layer| layer_surface_owner(&layer));
        }
    }

    fn remove(&self, record: &Rc<Record>, should_restore_focus: bool) {
        if !record.is_attached.get() {
            return;
        }
        if self
            .mouse
            .borrow()
            .as_ref()
            .is_some_and(|mouse| Rc::ptr_eq(&mouse.record, record))
        {
            self.cancel_mouse();
        }
        if self
            .keyboard
            .borrow()
            .as_ref()
            .is_some_and(|keyboard| Rc::ptr_eq(&keyboard.record, record))
        {
            self.cancel_keyboard();
        }
        if self.gesture.borrow().as_ref().is_some_and(|gesture| {
            Rc::ptr_eq(&gesture.original, record)
                || gesture
                    .current
                    .as_ref()
                    .is_some_and(|current| Rc::ptr_eq(current, record))
        }) {
            self.cancel_gesture();
        }
        let tooltip = record.tooltip.borrow_mut().take();
        let should_restore_focus =
            should_restore_focus && tooltip.as_ref().is_some_and(FeedbackTooltip::had_focus);
        drop(tooltip);
        record.timers.borrow_mut().clear();
        paint(Some(record), Paint::Clear);
        record.is_attached.set(false);
        self.records
            .borrow_mut()
            .retain(|other| !other.ptr_eq(&Rc::downgrade(record)));
        if should_restore_focus {
            let active = self.document.active_element();
            if active.is_none()
                || active.as_ref() == Some(&record.root)
                || active
                    .as_ref()
                    .is_some_and(|active| active.tag_name() == "BODY")
            {
                let replacement =
                    find_marked(&self.document, &record.config.borrow().id, &MARKERS[..2]);
                if let Some(replacement) = replacement
                    .filter(|replacement| replacement != &record.root)
                    .and_then(|replacement| replacement.dyn_into::<HtmlElement>().ok())
                {
                    let options = FocusOptions::new();
                    options.set_prevent_scroll(true);
                    let _ = replacement.focus_with_options(&options);
                }
            }
        }
        if self.records.borrow().is_empty() {
            self.listeners.borrow_mut().clear();
            *self.removal.borrow_mut() = None;
            let _ = REGISTRIES.try_with(|registries| {
                registries
                    .borrow_mut()
                    .retain(|registry| !std::ptr::eq(registry.as_ptr(), self))
            });
        }
    }
}

fn accepted_group(root: &Element, group: Option<&Element>) -> bool {
    group.is_none_or(|group| {
        is_tracked(root) && group_owner(root).as_ref() == Some(group) && !is_menu(root)
    })
}

fn inside_group(host: &Element, x: f64, y: f64) -> bool {
    let bounds = Bounds::read(host);
    let Some(html) = host.dyn_ref::<HtmlElement>() else {
        return true;
    };
    let scale = |size: f64, offset: i32| {
        if size != 0.0 && offset != 0 {
            size / f64::from(offset)
        } else {
            1.0
        }
    };
    let scale_x = scale(bounds.width, html.offset_width());
    let scale_y = scale(bounds.height, html.offset_height());
    let growth = |side| {
        html.style()
            .get_property_value(&format!("--_group-hit-{side}"))
            .unwrap_or_default()
            .trim()
            .trim_end_matches("px")
            .parse::<f64>()
            .unwrap_or(0.0)
    };
    x >= bounds.left - growth("left") * scale_x
        && x <= bounds.right + growth("right") * scale_x
        && y >= bounds.top - growth("top") * scale_y
        && y <= bounds.bottom + growth("bottom") * scale_y
}

impl Registry {
    fn listen(self: &Rc<Self>) -> Option<()> {
        for kind in [
            "keydown",
            "keyup",
            "focusout",
            "pointerdown",
            "pointermove",
            "pointerup",
            "pointercancel",
            "touchcancel",
            "dragstart",
            "click",
            "scroll",
            "visibilitychange",
        ] {
            let weak = Rc::downgrade(self);
            let listener = listen_input(
                &self.document,
                kind,
                move |event| {
                    if let Some(registry) = weak.upgrade() {
                        registry.input(kind, &event);
                    }
                    Ok(())
                },
                InputListenerOptions {
                    is_capture: true,
                    is_passive: matches!(kind, "pointerdown" | "touchcancel" | "scroll"),
                    ..Default::default()
                },
            )
            .ok()?;
            self.listeners.borrow_mut().push(listener);
        }
        for kind in ["blur", "keydown"] {
            let weak = Rc::downgrade(self);
            let listener = listen_input(
                &self.view,
                kind,
                move |event| {
                    if let Some(registry) = weak.upgrade() {
                        if kind == "blur" {
                            registry.cancel_input();
                        } else if let Some(key) = event.dyn_ref::<KeyboardEvent>() {
                            registry.keydown(key, true);
                        }
                    }
                    Ok(())
                },
                Default::default(),
            )
            .ok()?;
            self.listeners.borrow_mut().push(listener);
        }
        Some(())
    }

    fn cancel_input(&self) {
        self.cancel_gesture();
        self.cancel_mouse();
        self.cancel_keyboard();
        // Tooltip subscribes to its own visibility and blur dismissal.
    }

    fn input(self: &Rc<Self>, kind: &str, event: &Event) {
        if let Some(pointer) = event.dyn_ref::<PointerEvent>() {
            match kind {
                "pointerdown" => self.pointer_down(pointer),
                "pointermove" => self.pointer_move(pointer),
                "pointerup" => self.pointer_up(pointer),
                "pointercancel" => {
                    if self
                        .mouse
                        .borrow()
                        .as_ref()
                        .is_some_and(|mouse| mouse.pointer_id == pointer.pointer_id())
                    {
                        self.cancel_mouse();
                    } else if self.gesture.borrow().as_ref().is_some_and(|gesture| {
                        !gesture.original.is_local || gesture.pointer_id == pointer.pointer_id()
                    }) {
                        self.cancel_gesture();
                    }
                }
                _ => {}
            }
        }
        match kind {
            "keydown" => {
                if let Some(key) = event.dyn_ref::<KeyboardEvent>() {
                    self.keydown(key, false);
                }
            }
            "keyup" => {
                if let Some(key) = event.dyn_ref::<KeyboardEvent>()
                    && self
                        .keyboard
                        .borrow()
                        .as_ref()
                        .is_some_and(|press| press.key == key.key())
                {
                    let keyboard = self.keyboard.borrow_mut().take();
                    if let Some(keyboard) = keyboard {
                        self.release(&keyboard.record);
                    }
                }
            }
            "focusout" => {
                let target = element(event.target());
                if self
                    .keyboard
                    .borrow()
                    .as_ref()
                    .is_some_and(|press| Some(&press.target) == target.as_ref())
                    && target
                        != event
                            .dyn_ref::<FocusEvent>()
                            .and_then(FocusEvent::related_target)
                            .and_then(|target| target.dyn_into().ok())
                {
                    self.cancel_keyboard();
                }
            }
            "touchcancel" => {
                if self.is_coarse()
                    && self
                        .gesture
                        .borrow()
                        .as_ref()
                        .is_some_and(|gesture| gesture.original.is_local)
                {
                    self.cancel_gesture();
                }
            }
            "dragstart" => {
                self.cancel_mouse();
                if self
                    .gesture
                    .borrow()
                    .as_ref()
                    .is_some_and(|gesture| gesture.original.is_local)
                {
                    self.cancel_gesture();
                }
            }
            "click" => self.click(event),
            "scroll" => {
                self.last_scroll.set(now_ms(&self.view));
                let target = event
                    .target()
                    .and_then(|target| target.dyn_into::<Node>().ok());
                if self.gesture.borrow().as_ref().is_some_and(|gesture| {
                    !gesture.original.is_local
                        || target
                            .as_ref()
                            .is_some_and(|target| target.contains(Some(&gesture.original.root)))
                }) {
                    self.cancel_gesture();
                }
            }
            "visibilitychange" if self.document.hidden() => self.cancel_input(),
            _ => {}
        }
    }

    fn keydown(&self, event: &KeyboardEvent, is_bubble: bool) {
        let key = event.key();
        if event.is_composing() || event.key_code() == 229 {
            return;
        }
        let Some(target) = element(event.target()) else {
            return;
        };
        if is_bubble {
            if !self.is_coarse() || key != " " || event.repeat() || event.default_prevented() {
                return;
            }
            let Some(record) = self
                .find(&target)
                .filter(|record| record.is_local && enabled(record))
            else {
                return;
            };
            if target.tag_name() != "BUTTON"
                && !(target.tag_name() == "INPUT"
                    && matches!(
                        property(target.as_ref(), "type").as_string().as_deref(),
                        Some("button" | "image" | "reset" | "submit")
                    ))
            {
                return;
            }
            self.cancel_keyboard();
            self.clear_local_ancestors(Some(&target));
            self.clear_local(&record);
            paint(Some(&record), Paint::On);
            *self.keyboard.borrow_mut() = Some(KeyboardPress {
                record,
                target,
                key,
            });
            return;
        }
        let action = target
            .has_attribute("data-astryx-container-action")
            .then(|| closest(&target, CONTAINER))
            .flatten()
            .filter(|root| root.query_selector(ACTION).ok().flatten().as_ref() == Some(&target));
        let Some(record) = self
            .find(&target)
            .or_else(|| action.as_ref().and_then(|root| self.find(root)))
            .filter(|record| !record.is_local)
        else {
            return;
        };
        if let Some(tooltip) = record.tooltip.borrow().as_ref() {
            tooltip.mark_keyboard_focus();
        }
        let is_action_key = if action.is_some() {
            key == "Enter" || (key == " " && target.tag_name() != "A")
        } else {
            key == " " && record.root.tag_name() == "BUTTON"
        };
        if (self.is_coarse() || is_container(&record.root)) && is_action_key && enabled(&record) {
            if self
                .keyboard
                .borrow()
                .as_ref()
                .is_some_and(|press| !Rc::ptr_eq(&press.record, &record))
            {
                self.cancel_keyboard();
            }
            paint(Some(&record), Paint::On);
            *self.keyboard.borrow_mut() = Some(KeyboardPress {
                record,
                target,
                key,
            });
        }
    }

    fn pointer_down(self: &Rc<Self>, event: &PointerEvent) {
        if !event.is_primary() || event.button() != 0 {
            return;
        }
        self.suppressed.borrow_mut().take();
        let Some(target) = element(event.target()) else {
            return;
        };
        self.clear_nested_containers(&target);
        let nearest = closest(&target, PRESS_ROOT);
        self.clear_local_ancestors(nearest.as_ref());
        let direct = nearest.as_ref().and_then(|root| self.find(root));
        let pointer_type = event.pointer_type();
        let point = point(event);
        let is_touch = pointer_type == "touch";
        let record = if is_touch && !direct.as_ref().is_some_and(|direct| direct.is_local) {
            self.hit(point.0, point.1, None)
        } else {
            direct
        };
        let Some(record) = record else { return };
        if record.is_local {
            if !enabled(&record) {
                return;
            }
            if pointer_type == "mouse" {
                if !self.is_coarse() {
                    return;
                }
                self.cancel_mouse();
                self.clear_local(&record);
                paint(Some(&record), Paint::On);
                *self.mouse.borrow_mut() = Some(MousePress {
                    record,
                    pointer_id: event.pointer_id(),
                });
                return;
            }
            self.clear_local(&record);
        }
        if is_container(&record.root) && nested_container_target(&target, &record.root) {
            paint(Some(&record), Paint::Clear);
            return;
        }
        record.has_touch_press.set(is_touch);
        if !record.is_local
            && let Some(tooltip) = record.tooltip.borrow().as_ref()
        {
            tooltip.mark_pointer_focus();
            if !tooltip.is_pinned() {
                tooltip.hide();
            }
        }
        let native_target = nearest.unwrap_or(target);
        let is_enabled = enabled(&record);
        let is_contact = is_touch || (record.is_local && pointer_type == "pen");
        let is_coarse = self.is_coarse();
        let is_scrolling = self.is_scrolling(&record.root);
        let group = (is_tracked(&record.root)
            && is_coarse
            && (is_touch || pointer_type == "pen")
            && !is_menu(&record.root))
        .then(|| group_owner(&record.root))
        .flatten()
        .filter(|owner| owner.get_attribute("aria-disabled").as_deref() != Some("true"));
        let mode = if !is_enabled {
            if !is_touch || record.config.borrow().tooltip.is_none() {
                return;
            }
            GestureMode::Hint
        } else if !is_contact && !is_coarse && !is_container(&record.root) {
            return;
        } else if let Some(owner) = group {
            GestureMode::Group {
                owner,
                is_scrolling,
            }
        } else if !record.is_local
            && is_contact
            && is_scrolling
            && now_ms(&self.view) - self.last_scroll.get() < SCROLL_GUARD_MS
        {
            GestureMode::Cancelled {
                group: None,
                is_hint: false,
            }
        } else {
            GestureMode::Direct { is_scrolling }
        };
        if let Some(previous) = self.gesture.borrow_mut().take() {
            paint(previous.current.as_deref(), Paint::Clear);
        }
        let mut gesture = Gesture {
            original: record.clone(),
            current: Some(record.clone()),
            native_target,
            pointer_id: event.pointer_id(),
            start: point,
            mode,
            timer: None,
        };
        if matches!(gesture.mode, GestureMode::Direct { is_scrolling: true }) && is_contact {
            let weak = Rc::downgrade(self);
            let pointer_id = gesture.pointer_id;
            let left = (SCROLL_GUARD_MS - (now_ms(&self.view) - event.time_stamp())).max(0.0);
            gesture.timer = Timer::new(&self.view, left, move || {
                if let Some(registry) = weak.upgrade()
                    && let Some(gesture) = registry.gesture.borrow().as_ref().filter(|gesture| {
                        gesture.pointer_id == pointer_id
                            && !matches!(gesture.mode, GestureMode::Cancelled { .. })
                    })
                {
                    paint(gesture.current.as_deref(), Paint::On);
                }
            });
        } else if !matches!(
            gesture.mode,
            GestureMode::Hint | GestureMode::Cancelled { .. }
        ) {
            paint(Some(&record), Paint::On);
        }
        *self.gesture.borrow_mut() = Some(gesture);
    }

    fn pointer_move(&self, event: &PointerEvent) {
        let mut pressed = self.gesture.borrow_mut();
        let Some(gesture) = pressed.as_mut().filter(|gesture| {
            gesture.pointer_id == event.pointer_id()
                && !matches!(gesture.mode, GestureMode::Cancelled { .. })
        }) else {
            return;
        };
        let (x, y) = point(event);
        let dx = (x - gesture.start.0).abs();
        let dy = (y - gesture.start.1).abs();
        if matches!(gesture.mode, GestureMode::Hint) {
            if dx.hypot(dy) > PAN_LIMIT {
                gesture.mode = GestureMode::Cancelled {
                    group: None,
                    is_hint: true,
                };
            }
            return;
        }
        let cross = gesture.group().map_or_else(
            || dx.hypot(dy),
            |group| {
                if group.get_attribute("data-orientation").as_deref() == Some("vertical") {
                    dx
                } else {
                    dy
                }
            },
        );
        if (gesture.is_scrolling()
            || gesture.original.is_local
            || is_container(&gesture.original.root))
            && cross > PAN_LIMIT
        {
            gesture.timer = None;
            paint(gesture.current.as_deref(), Paint::Clear);
            gesture.mode = GestureMode::Cancelled {
                group: gesture.group().cloned(),
                is_hint: false,
            };
            return;
        }
        if gesture.original.is_local {
            return;
        }
        let candidate = self.hit(x, y, gesture.group()).filter(|candidate| {
            (gesture.group().is_some() || Rc::ptr_eq(candidate, &gesture.original))
                && enabled(candidate)
        });
        if !same_record(candidate.as_ref(), gesture.current.as_ref()) {
            paint(gesture.current.as_deref(), Paint::Clear);
            gesture.current = candidate;
            paint(gesture.current.as_deref(), Paint::On);
        }
        if gesture.group().is_some() && (dx > PAN_LIMIT || dy > PAN_LIMIT) {
            event.prevent_default();
        }
    }

    fn pointer_up(self: &Rc<Self>, event: &PointerEvent) {
        if self
            .mouse
            .borrow()
            .as_ref()
            .is_some_and(|mouse| mouse.pointer_id == event.pointer_id())
        {
            let mouse = self.mouse.borrow_mut().take();
            if let Some(mouse) = mouse {
                self.release(&mouse.record);
            }
        }
        if !self
            .gesture
            .borrow()
            .as_ref()
            .is_some_and(|gesture| gesture.pointer_id == event.pointer_id())
        {
            return;
        }
        let Some(mut gesture) = self.gesture.borrow_mut().take() else {
            return;
        };
        gesture.timer = None;
        if matches!(gesture.mode, GestureMode::Hint) {
            if let Some(tooltip) = gesture.original.tooltip.borrow().as_ref() {
                tooltip.preview();
            }
            return;
        }
        if matches!(gesture.mode, GestureMode::Cancelled { is_hint: true, .. }) {
            return;
        }
        if matches!(gesture.mode, GestureMode::Cancelled { .. })
            || (gesture.group().is_none() && gesture.current.is_none())
        {
            paint(gesture.current.as_deref(), Paint::Clear);
            if !gesture.original.is_local {
                self.suppress(&gesture);
            }
            return;
        }
        if let Some(group) = gesture.group() {
            let (x, y) = point(event);
            let candidate = self.hit(x, y, Some(group));
            if !same_record(candidate.as_ref(), gesture.current.as_ref()) {
                paint(gesture.current.as_deref(), Paint::Clear);
                gesture.current = candidate;
            }
        }
        let Some(current) = gesture
            .current
            .as_ref()
            .filter(|record| record.root.is_connected() && enabled(record))
        else {
            paint(gesture.current.as_deref(), Paint::Clear);
            if !gesture.original.is_local {
                self.suppress(&gesture);
            }
            return;
        };
        if current.root.has_attribute("data-astryx-press") {
            self.release(current);
        } else {
            paint(Some(current), Paint::On);
            let epoch = current.epoch.get();
            let weak = Rc::downgrade(self);
            self.later(current, FLASH_MS, move |record| {
                if let Some(registry) = weak.upgrade().filter(|_| record.epoch.get() == epoch) {
                    registry.release(&record);
                }
            });
        }
        let target = event
            .target()
            .and_then(|target| target.dyn_into::<Node>().ok());
        if !current.is_local
            && (gesture.group().is_some() || !gesture.original.root.contains(target.as_ref()))
        {
            if let Some(html) = current.root.dyn_ref::<HtmlElement>() {
                html.click();
            }
            self.suppress(&gesture);
        }
    }

    fn click(&self, event: &Event) {
        let target = event
            .target()
            .and_then(|target| target.dyn_into::<Node>().ok());
        let click = event.dyn_ref::<MouseEvent>();
        let pointer = property(event.as_ref(), "pointerId");
        let is_touch = property(
            &property(event.as_ref(), "sourceCapabilities"),
            "firesTouchEvents",
        )
        .as_bool()
            == Some(true);
        let should_suppress = self.suppressed.borrow().as_ref().is_some_and(|guard| {
            now_ms(&self.view) < guard.until
                && guard.target.contains(target.as_ref())
                && event.is_trusted()
                && click.is_some_and(|click| click.detail() > 0)
                && (pointer.is_undefined()
                    || pointer.as_f64() == Some(f64::from(guard.pointer_id))
                    || is_touch)
        });
        if should_suppress {
            event.prevent_default();
            event.stop_immediate_propagation();
            self.suppressed.borrow_mut().take();
        }
    }
}

fn point(event: &PointerEvent) -> (f64, f64) {
    (
        number(event.as_ref(), "clientX"),
        number(event.as_ref(), "clientY"),
    )
}

fn same_record(first: Option<&Rc<Record>>, second: Option<&Rc<Record>>) -> bool {
    match (first, second) {
        (Some(first), Some(second)) => Rc::ptr_eq(first, second),
        (None, None) => true,
        _ => false,
    }
}
