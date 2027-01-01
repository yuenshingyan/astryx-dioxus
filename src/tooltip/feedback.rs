// Tooltip decisions for the original press-interest adapter and Text surfaces.
use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{
    Document, Element, Event, EventTarget, FocusEvent, KeyboardEvent, Node, PointerEvent, Window,
};

use super::native::{
    IntentTimer, copy_theme, description, event_node, hide, is_open, position_fallback, show,
    top_open, track_open,
};
use super::truncation_presentation::TruncationTip;
use crate::hooks::use_announce::{AnnouncePoliteness, Announcer};
use crate::layer::layer_surface_press::{
    LayerSurfaceLease, LayerSurfaceScope, register_layer_surface,
};
use crate::layer::use_touch_trigger::{TruncationDismissal, is_action_trigger};
use crate::private_attributes::layer_root::mark_layer_root;
use crate::text::truncation_tooltip::cut_text_on_keyboard_focus;
use crate::utils::ime::is_ime_key_event;
use crate::utils::input_stream::{
    InputClaim, InputListenerOptions, InputSubscription, InputSubscriptionOptions, listen_input,
    subscribe_input,
};
use crate::utils::trigger_focus::is_focus_on_trigger;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Document)]
    type SurfaceDocument;
    #[wasm_bindgen(method, structural, catch, js_name = createComment)]
    fn create_comment(this: &SurfaceDocument, text: &str) -> Result<Node, JsValue>;
}

thread_local! {
    static MANAGERS: RefCell<Vec<Weak<Manager>>> = const { RefCell::new(Vec::new()) };
}

pub(crate) type TooltipVisibility = dyn Fn(&Element, Option<(&Element, bool)>);

/// Consumer-owned policy callbacks. Tooltip owns preview, hold and dismissal.
/// The visibility callback receives the rendered surface and whether it is pinned.
pub(crate) struct FeedbackTooltipPolicy {
    pub(crate) is_enabled: Box<dyn Fn(&Element) -> bool>,
    pub(crate) is_hover_only: Box<dyn Fn(&Element) -> bool>,
    pub(crate) on_visibility: Box<TooltipVisibility>,
}

#[derive(Clone, PartialEq)]
pub(crate) struct FeedbackTooltipConfig {
    pub(crate) id: String,
    pub(crate) text: Option<String>,
    pub(crate) is_icon_only: bool,
    pub(crate) is_disabled: bool,
    pub(crate) should_always_count_focus: bool,
}

pub(crate) struct FeedbackTooltip {
    manager: Rc<Manager>,
    record: Rc<RefCell<Record>>,
}

struct Manager {
    document: Document,
    view: Window,
    records: RefCell<Vec<Weak<RefCell<Record>>>>,
    visible: RefCell<Weak<RefCell<Record>>>,
    is_keyboard: Cell<bool>,
    listeners: RefCell<Vec<InputSubscription>>,
}

struct Record {
    root: Element,
    config: FeedbackTooltipConfig,
    policy: Option<FeedbackTooltipPolicy>,
    kind: TipKind,
    announcer: Option<Announcer>,
    is_pinned: bool,
    is_tap_open: bool,
    is_focused: bool,
    is_counted_focus: bool,
    had_focus: bool,
    has_pointer_focus: bool,
    show_timer: Option<IntentTimer>,
    hide_timer: Option<IntentTimer>,
    tip: Option<Surface>,
}

enum TipKind {
    Explicit,
    Truncation,
}

struct Surface {
    node: Element,
    truncation: Option<TruncationTip>,
    lease: Option<LayerSurfaceLease>,
    home: Option<Node>,
    is_owned: bool,
    is_automatic: bool,
    owns_description: bool,
    _listeners: Vec<InputSubscription>,
}

impl FeedbackTooltip {
    pub(crate) fn attach(
        root: &Element,
        config: FeedbackTooltipConfig,
        policy: Option<FeedbackTooltipPolicy>,
    ) -> Option<Self> {
        Self::register(root, config, policy, TipKind::Explicit)
    }

    pub(crate) fn attach_truncation(root: &Element, id: String) -> Option<Self> {
        Self::register(
            root,
            FeedbackTooltipConfig {
                id,
                text: None,
                is_icon_only: false,
                is_disabled: false,
                should_always_count_focus: false,
            },
            None,
            TipKind::Truncation,
        )
    }

    fn register(
        root: &Element,
        config: FeedbackTooltipConfig,
        policy: Option<FeedbackTooltipPolicy>,
        kind: TipKind,
    ) -> Option<Self> {
        let manager = Manager::for_document(root.owner_document()?)?;
        let record = Rc::new(RefCell::new(Record {
            root: root.clone(),
            config,
            policy,
            kind,
            announcer: None,
            is_pinned: false,
            is_tap_open: false,
            is_focused: manager.document.active_element().as_ref() == Some(root),
            is_counted_focus: false,
            had_focus: false,
            has_pointer_focus: false,
            show_timer: None,
            hide_timer: None,
            tip: None,
        }));
        manager.records.borrow_mut().push(Rc::downgrade(&record));
        record.borrow().sync_description();
        if record.borrow().is_focused {
            manager.focus(&record);
        }
        Some(Self { manager, record })
    }

    pub(crate) fn preview(&self) {
        self.manager.preview(&self.record);
    }

    /// Allow a field wrapper to adopt focus already inside it at registration.
    pub(crate) fn refresh_focus_within(&self) {
        let active = self.manager.document.active_element();
        let mut record = self.record.borrow_mut();
        record.is_focused = record.root.contains(active.as_deref());
        let is_focused = record.is_focused;
        drop(record);
        if is_focused {
            self.manager.focus(&self.record);
        }
    }

    pub(crate) fn show(&self, should_keep_preview: bool) {
        let can_hold = {
            let record = self.record.borrow();
            !record.is_pinned
                && !record.config.is_disabled
                && record
                    .root
                    .closest("[inert],:disabled,[disabled],[aria-disabled=\"true\"]")
                    .ok()
                    .flatten()
                    .is_none()
        };
        if !can_hold {
            return;
        }
        if !(should_keep_preview && self.is_open()) {
            self.preview();
        }
        if !self.is_open() {
            return;
        }
        let mut record = self.record.borrow_mut();
        record.cancel_timers();
        record.is_pinned = true;
        record.report();
        record.announce(&self.record);
    }

    pub(crate) fn hide(&self) {
        self.manager.hide(&self.record);
    }
    pub(crate) fn is_pinned(&self) -> bool {
        self.record.borrow().is_pinned
    }
    pub(crate) fn is_open(&self) -> bool {
        self.record.borrow().is_open()
    }
    pub(crate) fn had_focus(&self) -> bool {
        let record = self.record.borrow();
        record.is_focused || record.had_focus
    }

    pub(crate) fn mark_pointer_focus(&self) {
        self.record.borrow_mut().has_pointer_focus = true;
    }
    pub(crate) fn mark_keyboard_focus(&self) {
        self.record.borrow_mut().has_pointer_focus = false;
    }

    pub(crate) fn update(&self, config: FeedbackTooltipConfig) {
        let (was_open, is_focused, has_policy, text) = {
            let mut record = self.record.borrow_mut();
            if record.config == config {
                return;
            }
            record.config = config;
            record.sync_description();
            (
                record.is_open(),
                record.is_focused,
                record.policy.is_some(),
                record.config.text.clone(),
            )
        };
        if !was_open {
            return;
        }
        if has_policy {
            let Some(text) = text.filter(|text| !text.trim().is_empty()) else {
                self.hide();
                return;
            };
            let mut record = self.record.borrow_mut();
            if let Some(tip) = &record.tip
                && tip.node.text_content().as_deref() != Some(text.as_str())
            {
                tip.node.set_text_content(Some(&text));
                if record.is_pinned {
                    record.announce(&self.record);
                }
            }
            record.position();
        } else {
            self.hide();
            if is_focused {
                self.manager.focus(&self.record);
            }
        }
    }

    /// Root of a rendered or retained surface without leaking its ownership.
    pub(crate) fn surface(&self) -> Option<Element> {
        self.record
            .borrow()
            .tip
            .as_ref()
            .map(|surface| surface.node.clone())
    }

    pub(crate) fn mount_truncation(&self, text: &str) -> bool {
        let root = self.record.borrow().root.clone();
        if self
            .record
            .borrow()
            .caller_tooltip(&root, &self.manager.document)
        {
            return false;
        }
        let mut parent = root.parent_element();
        while let Some(node) = parent {
            if self.manager.records().iter().any(|record| {
                let record = record.borrow();
                record.root == node && record.config.text.is_some()
            }) || self
                .record
                .borrow()
                .caller_tooltip(&node, &self.manager.document)
            {
                return false;
            }
            parent = node.parent_element();
        }
        self.manager.present(&self.record, text, true, true)
    }

    pub(crate) fn remove_truncation(&self) {
        self.hide();
        let mut record = self.record.borrow_mut();
        let root = record.root.clone();
        if let Some(surface) = record.tip.take() {
            surface.remove(&root);
        }
    }

    pub(crate) fn hover_truncation(&self, read: impl Fn() -> Option<String> + 'static) {
        self.record.borrow_mut().cancel_timers();
        self.manager
            .later(&self.record, 200, true, move |manager, record| {
                if let Some(text) = read() {
                    manager.present(record, &text, true, false);
                }
            });
    }

    pub(crate) fn leave_truncation(&self, next: Option<&Node>) {
        let mut record = self.record.borrow_mut();
        record.show_timer = None;
        let should_hide = !record.is_tap_open
            && !record
                .tip
                .as_ref()
                .is_some_and(|tip| tip.node.contains(next));
        drop(record);
        if should_hide {
            self.manager.hide_later(&self.record);
        }
    }

    pub(crate) fn press_truncation(&self, is_touch: bool) {
        self.record.borrow_mut().cancel_timers();
        if !is_touch {
            self.hide();
        }
    }

    pub(crate) fn focus_truncation(&self, target: Option<&EventTarget>, text: &str) {
        let mut record = self.record.borrow_mut();
        record.is_counted_focus = is_focus_on_trigger(target, &record.root);
        if !record.is_counted_focus {
            return;
        }
        record.cancel_timers();
        drop(record);
        self.manager.present(&self.record, text, true, false);
    }

    pub(crate) fn blur_truncation(&self, target: Option<&EventTarget>) {
        let mut record = self.record.borrow_mut();
        if !record.is_counted_focus && !is_focus_on_trigger(target, &record.root) {
            return;
        }
        record.is_counted_focus = false;
        drop(record);
        self.manager.hide_later(&self.record);
    }

    pub(crate) fn tap_truncation(&self, target: &Element, text: &str) {
        let record = self.record.borrow();
        let disabled = target
            .closest(":disabled,[aria-disabled=\"true\"]")
            .ok()
            .flatten()
            .is_some();
        if !disabled && target.closest("input,textarea,select,[contenteditable]:not([contenteditable=\"false\"]),[role=\"textbox\"],[role=\"searchbox\"],[role=\"spinbutton\"],[role=\"combobox\"],[role=\"listbox\"],[role=\"slider\"]").ok().flatten().is_some_and(|field| field != record.root) { return; }
        let should_hide = (!disabled && is_action_trigger(&record.root))
            || record.is_tap_open
            || record.is_open();
        drop(record);
        if should_hide {
            self.hide();
        } else if self.manager.present(&self.record, text, true, false) {
            self.record.borrow_mut().is_tap_open = true;
        }
    }
}

impl Drop for FeedbackTooltip {
    fn drop(&mut self) {
        self.hide();
        self.manager
            .records
            .borrow_mut()
            .retain(|record| !record.ptr_eq(&Rc::downgrade(&self.record)));
        let mut record = self.record.borrow_mut();
        let root = record.root.clone();
        if let Some(surface) = record.tip.take() {
            surface.remove(&root);
        }
        if record.policy.is_none() && !record.is_truncation() && !record.renders_description() {
            description(&root, &record.tip_id(), false);
        }
    }
}

impl Surface {
    fn restore_home(&mut self) {
        if let Some(home) = self.home.take() {
            if let Some(parent) = home.parent_node() {
                if self.node.is_connected() {
                    let _ = parent.replace_child(&self.node, &home);
                } else {
                    let _ = parent.remove_child(&home);
                }
            } else {
                self.node.remove();
            }
        }
    }

    fn remove(mut self, root: &Element) {
        if self.owns_description {
            description(root, &self.node.id(), false);
        }
        self.restore_home();
        if self.is_owned {
            self.node.remove();
        }
    }
}

impl Record {
    fn is_truncation(&self) -> bool {
        matches!(self.kind, TipKind::Truncation)
    }
    fn is_open(&self) -> bool {
        self.tip
            .as_ref()
            .is_some_and(|surface| is_open(&surface.node))
    }
    fn tip_id(&self) -> String {
        format!("{}-tooltip", self.config.id)
    }
    fn renders_description(&self) -> bool {
        self.root.has_attribute("data-astryx-rendered-tooltip")
    }
    fn is_hover_only(&self) -> bool {
        self.policy
            .as_ref()
            .is_some_and(|policy| (policy.is_hover_only)(&self.root))
    }
    fn sync_description(&self) {
        if self.policy.is_some() || self.is_truncation() || self.renders_description() {
            return;
        }
        let should_describe = self.config.text.as_ref().is_some_and(|text| {
            accessible_name(&self.root).is_none_or(|name| name.trim() != text.trim())
        });
        description(&self.root, &self.tip_id(), should_describe);
    }
    fn caller_tooltip(&self, root: &Element, document: &Document) -> bool {
        root.get_attribute("aria-describedby")
            .unwrap_or_default()
            .split_whitespace()
            .any(|token| {
                self.tip.as_ref().is_none_or(|tip| tip.node.id() != token)
                    && document
                        .get_element_by_id(token)
                        .is_some_and(|tip| tip.get_attribute("role").as_deref() == Some("tooltip"))
            })
    }
    fn cancel_timers(&mut self) {
        self.show_timer = None;
        self.hide_timer = None;
    }
    fn position(&self) {
        if let Some(tip) = &self.tip
            && tip.truncation.is_none()
        {
            position_fallback(&self.root, &tip.node, "above", "center", 8.0);
        }
    }
    fn report(&self) {
        if let Some(policy) = &self.policy {
            (policy.on_visibility)(
                &self.root,
                self.tip
                    .as_ref()
                    .filter(|tip| is_open(&tip.node))
                    .map(|tip| (&tip.node, self.is_pinned)),
            );
        }
    }
    fn announce(&mut self, record: &Rc<RefCell<Self>>) {
        let Some(surface) = &self.tip else { return };
        let weak = Rc::downgrade(record);
        let node = surface.node.clone();
        let announcer = self.announcer.get_or_insert_with(Announcer::new);
        announcer.withdraw_pending();
        announcer.announce(
            &self.root,
            node.text_content().unwrap_or_default(),
            AnnouncePoliteness::Polite,
            move || {
                weak.upgrade().is_some_and(|record| {
                    record.try_borrow().map_or_else(
                        |_| node.is_connected(),
                        |record| {
                            record.is_pinned && record.root.is_connected() && node.is_connected()
                        },
                    )
                })
            },
        );
    }
}

fn accessible_name(root: &Element) -> Option<String> {
    if root.has_attribute("aria-labelledby") {
        return None;
    }
    if let Some(label) = root.get_attribute("aria-label") {
        return Some(label);
    }
    let content = root
        .query_selector(".astryx-button__content")
        .ok()
        .flatten()
        .unwrap_or_else(|| root.clone());
    let content = content
        .clone_node_with_deep(true)
        .ok()?
        .dyn_into::<Element>()
        .ok()?;
    if let Ok(nodes) = content.query_selector_all("[aria-hidden=\"true\"]") {
        for index in 0..nodes.length() {
            if let Some(node) = nodes
                .item(index)
                .and_then(|node| node.dyn_into::<Element>().ok())
            {
                node.remove();
            }
        }
    }
    content.text_content()
}

impl Manager {
    fn for_document(document: Document) -> Option<Rc<Self>> {
        MANAGERS.with(|managers| {
            let mut managers = managers.borrow_mut();
            managers.retain(|manager| manager.strong_count() > 0);
            if let Some(manager) = managers
                .iter()
                .filter_map(Weak::upgrade)
                .find(|manager| manager.document == document)
            {
                return Some(manager);
            }
            let view = document.default_view()?;
            let manager = Rc::new(Self {
                document,
                view,
                records: RefCell::default(),
                visible: RefCell::default(),
                is_keyboard: Cell::new(true),
                listeners: RefCell::default(),
            });
            manager.listen()?;
            managers.push(Rc::downgrade(&manager));
            Some(manager)
        })
    }

    fn records(&self) -> Vec<Rc<RefCell<Record>>> {
        self.records
            .borrow()
            .iter()
            .filter_map(Weak::upgrade)
            .collect()
    }
    fn visible(&self) -> Option<Rc<RefCell<Record>>> {
        self.visible.borrow().upgrade()
    }

    fn interest(&self, target: Option<&Node>) -> Option<Rc<RefCell<Record>>> {
        let records = self.records();
        let mut nearest = None;
        let mut cursor = target.and_then(|node| node.dyn_ref::<Element>()).cloned();
        while let Some(element) = cursor {
            for record in records
                .iter()
                .filter(|record| record.borrow().root == element)
            {
                if record.borrow().config.text.is_some() {
                    return Some(record.clone());
                }
                if nearest.is_none() {
                    nearest = Some(record.clone());
                }
            }
            cursor = element.parent_element();
        }
        nearest.filter(|record| !record.borrow().is_truncation())
    }

    fn preview(self: &Rc<Self>, record: &Rc<RefCell<Record>>) {
        let text = record.borrow().config.text.clone();
        if let Some(text) = text {
            self.present(record, &text, false, false);
        }
    }

    fn focus(self: &Rc<Self>, record: &Rc<RefCell<Record>>) {
        let data = record.borrow();
        if data.is_truncation()
            || (data.has_pointer_focus && !data.config.should_always_count_focus)
            || data.is_hover_only()
        {
            return;
        }
        if data.config.text.is_some() {
            drop(data);
            self.preview(record);
            return;
        }
        if data.config.is_icon_only
            || data.has_pointer_focus
            || !self.is_keyboard.get()
            || !data.root.matches(":focus-visible").unwrap_or(false)
            || data.caller_tooltip(&data.root, &self.document)
        {
            return;
        }
        let text = data
            .root
            .query_selector(".astryx-button__label")
            .ok()
            .flatten()
            .and_then(|label| cut_text_on_keyboard_focus(&label));
        drop(data);
        if let Some(text) = text {
            self.present(record, &text, true, false);
        }
    }

    fn hide(&self, record: &Rc<RefCell<Record>>) {
        let mut data = record.borrow_mut();
        data.cancel_timers();
        data.is_pinned = false;
        data.is_tap_open = false;
        if let Some(announcer) = &data.announcer {
            announcer.withdraw_pending();
        }
        let root = data.root.clone();
        if let Some(surface) = &mut data.tip {
            track_open(&surface.node, false);
            surface.lease = None;
            if let Some(truncation) = &mut surface.truncation {
                truncation.hide();
            } else {
                hide(&surface.node);
                surface.restore_home();
            }
            if surface.is_automatic
                && surface.truncation.is_none()
                && let Some(surface) = data.tip.take()
            {
                surface.remove(&root);
            }
        }
        if self
            .visible()
            .is_some_and(|active| Rc::ptr_eq(&active, record))
        {
            *self.visible.borrow_mut() = Weak::new();
        }
        data.report();
    }

    fn present(
        self: &Rc<Self>,
        record: &Rc<RefCell<Record>>,
        text: &str,
        is_automatic: bool,
        is_closed: bool,
    ) -> bool {
        {
            let record = record.borrow();
            if text.is_empty()
                || !record.root.is_connected()
                || record
                    .policy
                    .as_ref()
                    .is_some_and(|policy| !(policy.is_enabled)(&record.root))
            {
                return false;
            }
            if record.is_pinned && record.is_open() {
                return true;
            }
        }
        if !is_closed {
            if let Some(visible) = self.visible().filter(|active| !Rc::ptr_eq(active, record)) {
                let active = visible.borrow();
                if active.is_pinned && active.root.is_connected() && active.is_open() {
                    return false;
                }
                drop(active);
                self.hide(&visible);
            }
            self.hide(record);
        }
        let mut data = record.borrow_mut();
        let is_truncation = data.is_truncation();
        if data.tip.as_ref().is_some_and(|surface| {
            !surface.node.is_connected() || surface.is_automatic != is_automatic
        }) && let Some(surface) = data.tip.take()
        {
            surface.remove(&data.root);
        }
        if data.tip.is_none() {
            let Some(surface) = self.make_surface(record, &data, is_automatic) else {
                return false;
            };
            data.tip = Some(surface);
        }
        let root = data.root.clone();
        let is_rendered = data.renders_description();
        let has_policy = data.policy.is_some();
        let is_hover_only = data.is_hover_only();
        let Some(surface) = &mut data.tip else {
            return false;
        };
        if let Some(truncation) = &surface.truncation {
            truncation.update(&root, &surface.node, text);
        } else {
            if surface.is_owned || !is_rendered {
                surface.node.set_text_content(Some(text));
            }
            copy_theme(
                &root,
                &surface.node,
                &[
                    "--color-background-inverted",
                    "--color-background-surface",
                    "--radius-container",
                    "--text-label-size",
                    "--text-label-leading",
                    "font-family",
                ],
            );
            if has_policy {
                copy_theme(&root, &surface.node, &["color-scheme"]);
            }
        }
        if !is_closed
            && has_policy
            && !surface.is_owned
            && is_hover_only
            && !is_automatic
            && let Ok(home) = self
                .document
                .unchecked_ref::<SurfaceDocument>()
                .create_comment("astryx-tooltip-home")
            && let Some(parent) = surface.node.parent_node()
            && parent.insert_before(&home, Some(&surface.node)).is_ok()
        {
            surface.home = Some(home);
            self.portal(&root, &surface.node);
        }
        if is_truncation {
            surface.owns_description |= description(&root, &surface.node.id(), true);
        } else if !is_automatic
            && !has_policy
            && !is_rendered
            && accessible_name(&root).is_none_or(|name| name.trim() != text.trim())
        {
            description(&root, &surface.node.id(), true);
        }
        if is_closed {
            return true;
        }
        surface.lease = register_layer_surface(
            &surface.node,
            Some(&root),
            LayerSurfaceScope::IncludePopoverParent,
        );
        let did_open = if let Some(truncation) = &mut surface.truncation {
            truncation.show()
        } else {
            show(&surface.node)
        };
        if !did_open {
            surface.lease = None;
            return false;
        }
        track_open(&surface.node, true);
        *self.visible.borrow_mut() = Rc::downgrade(record);
        data.position();
        data.report();
        true
    }

    fn portal(&self, root: &Element, tip: &Element) {
        if let Some(host) = root
            .closest("dialog:modal")
            .ok()
            .flatten()
            .or_else(|| self.document.body().map(Element::from))
        {
            let _ = host.append_child(tip);
        }
    }

    fn make_surface(
        self: &Rc<Self>,
        record: &Rc<RefCell<Record>>,
        data: &Record,
        is_automatic: bool,
    ) -> Option<Surface> {
        let id = data.tip_id();
        let existing = (!is_automatic)
            .then(|| self.document.get_element_by_id(&id))
            .flatten();
        let is_owned = existing.is_none();
        let tip = existing.or_else(|| self.document.create_element("div").ok())?;
        tip.set_id(&id);
        tip.set_class_name(if data.is_truncation() {
            "astryx-tooltip astryx-truncation-tooltip"
        } else {
            "astryx-tooltip astryx-button-tooltip"
        });
        tip.set_attribute("role", "tooltip").ok()?;
        tip.set_attribute("popover", "manual").ok()?;
        mark_layer_root(&tip).ok()?;
        if is_owned {
            if data.policy.is_some() {
                self.portal(&data.root, &tip);
            } else {
                let host = if data.is_truncation() {
                    data.root
                        .closest("a,button,[role=\"link\"],[role=\"button\"]")
                        .ok()
                        .flatten()
                        .unwrap_or_else(|| data.root.clone())
                } else {
                    data.root.clone()
                };
                host.parent_node()?
                    .insert_before(&tip, host.next_sibling().as_ref())
                    .ok()?;
            }
        }
        let truncation = if data.is_truncation() {
            match TruncationTip::new(&data.root, &tip) {
                Ok(truncation) => Some(truncation),
                Err(_) => {
                    if is_owned {
                        tip.remove();
                    }
                    return None;
                }
            }
        } else {
            None
        };
        let mut listeners = Vec::new();
        for kind in ["pointerenter", "pointerleave", "click"] {
            let manager = Rc::downgrade(self);
            let record = Rc::downgrade(record);
            if let Ok(listener) = listen_input(
                &tip,
                kind,
                move |event| {
                    if let Some(record) = record.upgrade()
                        && let Some(manager) = manager.upgrade()
                    {
                        match kind {
                            "pointerenter" => record.borrow_mut().hide_timer = None,
                            "pointerleave" if !record.borrow().is_pinned => {
                                manager.hide_later(&record)
                            }
                            "click" if record.borrow().policy.is_some() => {
                                event.prevent_default();
                                event.stop_propagation();
                            }
                            _ => {}
                        }
                    }
                    Ok(())
                },
                Default::default(),
            ) {
                listeners.push(listener);
            }
        }
        Some(Surface {
            node: tip,
            truncation,
            lease: None,
            home: None,
            is_owned,
            is_automatic,
            owns_description: false,
            _listeners: listeners,
        })
    }

    fn later(
        self: &Rc<Self>,
        record: &Rc<RefCell<Record>>,
        delay: i32,
        is_show: bool,
        action: impl FnOnce(&Rc<Self>, &Rc<RefCell<Record>>) + 'static,
    ) {
        let manager = Rc::downgrade(self);
        let weak = Rc::downgrade(record);
        let timer = IntentTimer::new(&self.view, delay, move || {
            if let Some(manager) = manager.upgrade()
                && let Some(record) = weak.upgrade()
            {
                action(&manager, &record);
            }
        });
        if is_show {
            record.borrow_mut().show_timer = timer;
        } else {
            record.borrow_mut().hide_timer = timer;
        }
    }

    fn hide_later(self: &Rc<Self>, record: &Rc<RefCell<Record>>) {
        self.later(record, 100, false, |manager, record| manager.hide(record));
    }

    fn listen(self: &Rc<Self>) -> Option<()> {
        let mut listeners = self.listeners.borrow_mut();
        for kind in [
            "focusin",
            "focusout",
            "pointerover",
            "pointerout",
            "pointerdown",
            "pointerup",
            "pointercancel",
            "scroll",
            "keydown",
            "visibilitychange",
        ] {
            let manager = Rc::downgrade(self);
            listeners.push(
                listen_input(
                    &self.document,
                    kind,
                    move |event| {
                        if let Some(manager) = manager.upgrade() {
                            manager.event(kind, event);
                        }
                        Ok(())
                    },
                    InputListenerOptions {
                        is_capture: true,
                        is_passive: matches!(
                            kind,
                            "pointerdown" | "pointerup" | "pointercancel" | "scroll"
                        ),
                        ..Default::default()
                    },
                )
                .ok()?,
            );
        }
        for kind in ["resize", "blur"] {
            let manager = Rc::downgrade(self);
            listeners.push(
                listen_input(
                    &self.view,
                    kind,
                    move |_| {
                        if let Some(manager) = manager.upgrade()
                            && let Some(active) = manager.visible()
                        {
                            if kind == "blur" {
                                manager.hide(&active);
                            } else {
                                active.borrow().position();
                            }
                        }
                        Ok(())
                    },
                    Default::default(),
                )
                .ok()?,
            );
        }
        let manager = Rc::downgrade(self);
        listeners.push(
            subscribe_input(
                &self.view,
                "keydown",
                move |event| {
                    if let Some(manager) = manager.upgrade()
                        && let Some(key) = event.dyn_ref::<KeyboardEvent>()
                        && key.key() == "Escape"
                        && !is_ime_key_event(key)
                        && !event.default_prevented()
                        && let Some(record) = manager.visible()
                    {
                        let is_top = record
                            .borrow()
                            .tip
                            .as_ref()
                            .is_some_and(|tip| top_open(&tip.node));
                        if is_top {
                            manager.hide(&record);
                            event.prevent_default();
                            event.stop_propagation();
                            return Ok(InputClaim::Claim);
                        }
                    }
                    Ok(InputClaim::Continue)
                },
                InputSubscriptionOptions {
                    can_cancel: true,
                    is_first: true,
                },
            )
            .ok()?,
        );
        Some(())
    }

    fn event(self: &Rc<Self>, kind: &str, event: Event) {
        let target = event_node(event.target());
        let pointer = event.dyn_ref::<PointerEvent>();
        let related = event_node(
            pointer
                .and_then(|event| event.related_target())
                .or_else(|| {
                    event
                        .dyn_ref::<FocusEvent>()
                        .and_then(FocusEvent::related_target)
                }),
        );
        match kind {
            "visibilitychange" => {
                if self.document.hidden()
                    && let Some(active) = self.visible()
                {
                    self.hide(&active);
                }
                return;
            }
            "keydown" => {
                if let Some(key) = event.dyn_ref::<KeyboardEvent>() {
                    if is_keyboard_navigation(key, target.as_ref()) {
                        self.is_keyboard.set(true);
                    }
                    for record in self.records() {
                        let mut record = record.borrow_mut();
                        if record.root.contains(target.as_ref())
                            || target
                                .as_ref()
                                .is_some_and(|target| target.contains(Some(&record.root)))
                        {
                            record.has_pointer_focus = false;
                        }
                    }
                }
                return;
            }
            "pointerdown" => {
                self.is_keyboard.set(false);
                if let Some(active) = self.visible() {
                    let data = active.borrow();
                    let is_outside = !data.is_tap_open
                        && !data.root.contains(target.as_ref())
                        && !data
                            .tip
                            .as_ref()
                            .is_some_and(|tip| tip.node.contains(target.as_ref()));
                    drop(data);
                    if is_outside {
                        self.hide(&active);
                    }
                }
            }
            "pointerup" | "pointercancel" | "scroll" => {
                if let Some(active) = self.visible() {
                    let dismissal = match kind {
                        "pointerup" => TruncationDismissal::Release(target.as_ref()),
                        "pointercancel" => TruncationDismissal::Cancel(target.as_ref()),
                        _ => TruncationDismissal::Scroll,
                    };
                    let should_dismiss = {
                        let data = active.borrow();
                        data.is_truncation()
                            && data.is_tap_open
                            && dismissal
                                .should_dismiss(&data.root, data.tip.as_ref().map(|tip| &tip.node))
                    };
                    if should_dismiss {
                        self.hide(&active);
                    } else if kind == "scroll" {
                        active.borrow().position();
                    }
                }
                return;
            }
            _ => {}
        }
        let Some(record) = self.interest(target.as_ref()) else {
            return;
        };
        match kind {
            "focusin" => {
                record.borrow_mut().is_focused = true;
                if record
                    .borrow()
                    .root
                    .get_attribute("aria-haspopup")
                    .as_deref()
                    == Some("menu")
                {
                    self.later(&record, 0, true, |manager, record| {
                        let data = record.borrow();
                        let active = manager.document.active_element();
                        if data.is_focused
                            && data.root.contains(active.as_deref())
                            && data.root.get_attribute("aria-expanded").as_deref() != Some("true")
                        {
                            drop(data);
                            manager.focus(record);
                        }
                    });
                } else {
                    self.focus(&record);
                }
            }
            "focusout" => {
                let mut data = record.borrow_mut();
                data.had_focus = data.is_focused;
                data.is_focused = false;
                data.has_pointer_focus = false;
                let should_hide = !data
                    .tip
                    .as_ref()
                    .is_some_and(|tip| tip.node.contains(related.as_ref()));
                drop(data);
                if should_hide {
                    self.hide(&record);
                }
                let weak = Rc::downgrade(&record);
                let task = wasm_bindgen::closure::Closure::once_into_js(move || {
                    if let Some(record) = weak.upgrade() {
                        let mut record = record.borrow_mut();
                        if record.root.is_connected() {
                            record.had_focus = false;
                        }
                    }
                });
                self.view.queue_microtask(task.unchecked_ref());
            }
            "pointerover" if pointer.is_some_and(|pointer| pointer.pointer_type() != "touch") => {
                let mut data = record.borrow_mut();
                if !data.root.contains(related.as_ref()) && data.config.text.is_some() {
                    data.cancel_timers();
                    drop(data);
                    self.later(&record, 200, true, |manager, record| {
                        manager.preview(record)
                    });
                }
            }
            "pointerout" => {
                let mut data = record.borrow_mut();
                if data.root.contains(related.as_ref()) {
                    return;
                }
                data.show_timer = None;
                let should_hide = data.is_open() && !data.is_focused && !data.is_pinned;
                drop(data);
                if should_hide {
                    self.hide_later(&record);
                }
            }
            "pointerdown" => {
                let mut data = record.borrow_mut();
                data.has_pointer_focus = true;
                let should_hide =
                    !data.is_pinned && (data.policy.is_none() || data.is_hover_only());
                drop(data);
                if should_hide {
                    self.hide(&record);
                }
            }
            _ => {}
        }
    }
}

pub(crate) fn is_keyboard_navigation(key: &KeyboardEvent, target: Option<&Node>) -> bool {
    matches!(
        key.key().as_str(),
        "Tab" | "Escape" | "ArrowLeft" | "ArrowRight" | "ArrowUp" | "ArrowDown"
    ) || target
        .and_then(|node| node.dyn_ref::<Element>())
        .and_then(|node| {
            node.closest("input,textarea,[contenteditable]")
                .ok()
                .flatten()
        })
        .is_none()
}
