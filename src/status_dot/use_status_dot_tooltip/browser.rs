use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Document, Element as DomElement, Event as DomEvent, HtmlElement, Node, Window};

use super::{Config, StatusDotTooltipSupport};
use crate::hooks::use_press_feedback::{PressFeedbackConfig, PressRegistration};
use crate::tooltip::feedback::FeedbackTooltipPolicy;
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::touch_hit_area::TouchHitArea;

const HOST: &str = "button,a[href],[role~=button],[role~=link],[role~=menuitem],[role~=menuitemcheckbox],[role~=menuitemradio],[role~=option]";
const ACTION: &str = "button,a[href],input,select,textarea,[contenteditable=''],[contenteditable=true],[role=button],[role=link]";
const BLOCKED: &str = "[inert],:disabled,[disabled],[aria-disabled=true]";

#[wasm_bindgen]
extern "C" {
    type MutationObserver;
    #[wasm_bindgen(constructor, catch)]
    fn new(callback: &Function) -> Result<MutationObserver, JsValue>;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Node, options: &Object) -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);
}

#[derive(Default)]
struct Mounted {
    root: Option<DomElement>,
    binding: Option<Rc<Binding>>,
}

impl Mounted {
    fn update(&mut self, config: Config) {
        if config.tooltip.is_none() {
            self.binding = None;
        } else if let Some(binding) = &self.binding {
            binding.update(config);
        } else if let Some(root) = &self.root {
            self.binding = Binding::attach(root, config);
        }
    }
}

pub(super) fn use_binding(config: Config) -> StatusDotTooltipSupport {
    let mounted = use_hook(|| Rc::new(RefCell::new(Mounted::default())));
    let cleanup = mounted.clone();
    use_drop(move || drop(cleanup.take()));
    let update = mounted.clone();
    use_effect(use_reactive(&config, move |config| {
        update.borrow_mut().update(config)
    }));
    let click = mounted.clone();
    let key_down = mounted.clone();
    let key_up = mounted.clone();
    StatusDotTooltipSupport {
        onmounted: EventHandler::new(move |event: MountedEvent| {
            drop(mounted.take());
            let mut mounted = mounted.borrow_mut();
            mounted.root = event.data().downcast::<DomElement>().cloned();
            mounted.update(config.clone());
        }),
        onclick: EventHandler::new(move |event: MouseEvent| {
            let Some(binding) = standalone(&click) else {
                return;
            };
            event.stop_propagation();
            if event.default_action_enabled() {
                event.prevent_default();
                if binding.state.is_own_click.get() && enabled(&binding.state.root) {
                    binding.toggle();
                }
            }
        }),
        onkeydown: EventHandler::new(move |event: KeyboardEvent| {
            let Some(binding) = standalone(&key_down) else {
                return;
            };
            if event.is_composing() {
                return;
            }
            let is_space = event.key() == Key::Character(" ".into());
            if !is_space && event.key() != Key::Enter {
                return;
            }
            event.stop_propagation();
            if !event.default_action_enabled() {
                return;
            }
            event.prevent_default();
            if event.is_auto_repeating() || !binding.state.is_active() {
                return;
            }
            if is_space {
                binding.state.is_space_armed.set(true);
            } else {
                binding.toggle();
            }
        }),
        onkeyup: EventHandler::new(move |event: KeyboardEvent| {
            let Some(binding) = standalone(&key_up) else {
                return;
            };
            if event.is_composing() {
                return;
            }
            let is_space = event.key() == Key::Character(" ".into());
            if !is_space && event.key() != Key::Enter {
                return;
            }
            event.stop_propagation();
            let should_activate = event.default_action_enabled();
            if should_activate {
                event.prevent_default();
            }
            if is_space
                && binding.state.is_space_armed.replace(false)
                && should_activate
                && binding.state.is_active()
            {
                binding.toggle();
            }
        }),
    }
}

fn standalone(mounted: &RefCell<Mounted>) -> Option<Rc<Binding>> {
    let binding = mounted.borrow().binding.clone()?;
    binding.sync();
    host(&binding.state.root).is_none().then_some(binding)
}

struct Binding {
    press: Option<PressRegistration>,
    state: Rc<Placement>,
    placement: Rc<DocumentPlacement>,
}

impl Binding {
    fn attach(root: &DomElement, config: Config) -> Option<Rc<Self>> {
        let document = root.owner_document()?;
        let state = Rc::new(Placement {
            root: root.clone(),
            config: RefCell::new(config.clone()),
            host: RefCell::new(None),
            attributes: RefCell::default(),
            name: RefCell::new(None),
            hit: RefCell::new(None),
            is_space_armed: Cell::new(false),
            is_own_click: Cell::new(true),
            surface: RefCell::new(None),
        });
        let weak = Rc::downgrade(&state);
        let policy = FeedbackTooltipPolicy {
            is_enabled: Box::new(enabled),
            is_hover_only: Box::new(|root| host(root).is_some()),
            on_visibility: Box::new(move |_, surface| {
                if let Some(state) = weak.upgrade() {
                    if surface.is_none() {
                        state.is_space_armed.set(false);
                    }
                    state
                        .surface
                        .replace(surface.map(|(tip, is_pinned)| (tip.id(), is_pinned)));
                    state.sync_surface();
                }
            }),
        };
        let press = PressRegistration::attach(root, press_config(config), Some(policy), false)?;
        let placement = DocumentPlacement::hold(document);
        let binding = Rc::new(Self {
            press: Some(press),
            state,
            placement,
        });
        binding
            .placement
            .dots
            .borrow_mut()
            .push(Rc::downgrade(&binding));
        binding.sync();
        Some(binding)
    }

    fn update(&self, config: Config) {
        let previous = self.state.config.replace(config.clone());
        self.state
            .attributes
            .borrow_mut()
            .release_caller_overrides(&previous, &config);
        if let Some(press) = &self.press {
            press.update(press_config(config));
        }
        self.sync();
    }

    fn sync(&self) {
        let state = &self.state;
        let host = host(&state.root);
        let is_standalone = host.is_none();
        let has_changed = *state.host.borrow() != host;
        if has_changed {
            state.host.replace(host);
            state.name.take();
        }
        let is_enabled = enabled(&state.root);
        if (has_changed || !is_enabled)
            && let Some(press) = &self.press
        {
            state.is_space_armed.set(false);
            press.hide();
        }
        state.attr("role", Some(if is_standalone { "button" } else { "img" }));
        state.attr("tabindex", is_standalone.then_some("0"));
        state.attr(
            "data-astryx-tooltip-placement",
            Some(if is_standalone {
                "standalone"
            } else {
                "nested"
            }),
        );
        let should_watch = is_standalone && is_enabled;
        if !should_watch {
            state.hit.take();
        } else if state.hit.borrow().is_none()
            && let Some(root) = state.root.dyn_ref::<HtmlElement>()
        {
            state.hit.replace(TouchHitArea::hold(root));
        }
        state.attr("data-astryx-hit-area", should_watch.then_some("true"));
        state.sync_name();
        state.sync_surface();
    }

    fn toggle(&self) {
        if let Some(press) = &self.press {
            if press.is_pinned() {
                press.hide();
            } else {
                press.show(false);
            }
        }
    }
}

impl Drop for Binding {
    fn drop(&mut self) {
        self.placement
            .dots
            .borrow_mut()
            .retain(|dot| dot.strong_count() != 0);
        self.press.take();
        self.state.hit.take();
        self.state.name.take();
        self.state.attributes.borrow_mut().restore(&self.state.root);
    }
}

thread_local! {
    static DOCUMENTS: RefCell<Vec<Weak<DocumentPlacement>>> = const { RefCell::new(Vec::new()) };
}

struct DocumentPlacement {
    document: Document,
    dots: RefCell<Vec<Weak<Binding>>>,
    observer: Option<(MutationObserver, Closure<dyn FnMut()>)>,
    _click: Option<InputSubscription>,
}

impl DocumentPlacement {
    fn hold(document: Document) -> Rc<Self> {
        DOCUMENTS.with_borrow_mut(|entries| {
            entries.retain(|entry| entry.strong_count() != 0);
            if let Some(entry) = entries
                .iter()
                .filter_map(Weak::upgrade)
                .find(|entry| entry.document == document)
            {
                return entry;
            }
            let entry = Rc::new_cyclic(|weak: &Weak<Self>| {
                let observe = weak.clone();
                let observer = document.document_element().and_then(|document_root| {
                    let callback = Closure::<dyn FnMut()>::own_aborting(move || {
                        if let Some(placement) = observe.upgrade() {
                            let dots = placement.dots.borrow().clone();
                            for dot in dots.iter().filter_map(Weak::upgrade) {
                                dot.sync();
                            }
                        }
                    });
                    let observer = MutationObserver::new(callback.as_ref().unchecked_ref()).ok()?;
                    let options = Object::new();
                    for key in ["subtree", "childList", "characterData", "attributes"] {
                        Reflect::set(&options, &key.into(), &true.into()).ok()?;
                    }
                    let filter = [
                        "role",
                        "href",
                        "id",
                        "alt",
                        "tabindex",
                        "aria-label",
                        "aria-labelledby",
                        "aria-describedby",
                        "aria-controls",
                        "aria-expanded",
                        "aria-hidden",
                        "hidden",
                        "class",
                        "style",
                        "disabled",
                        "aria-disabled",
                        "inert",
                    ]
                    .into_iter()
                    .map(JsValue::from_str)
                    .collect::<Array>();
                    Reflect::set(&options, &"attributeFilter".into(), &filter).ok()?;
                    observer.observe(&document_root, &options).ok()?;
                    Some((observer, callback))
                });
                let capture = weak.clone();
                let click = listen_input(
                    &document,
                    "click",
                    move |event: DomEvent| {
                        if let Some(placement) = capture.upgrade()
                            && let Some(target) = event
                                .target()
                                .and_then(|target| target.dyn_into::<DomElement>().ok())
                        {
                            let action = target.closest(ACTION).ok().flatten();
                            for dot in placement.dots.borrow().iter().filter_map(Weak::upgrade) {
                                let state = &dot.state;
                                if state.root.contains(Some(&target)) {
                                    state.is_own_click.set(
                                        action.as_ref().is_none_or(|action| {
                                            action.contains(Some(&state.root))
                                        }),
                                    );
                                }
                            }
                        }
                        Ok(())
                    },
                    InputListenerOptions {
                        is_capture: true,
                        ..InputListenerOptions::default()
                    },
                )
                .ok();
                Self {
                    document,
                    dots: RefCell::default(),
                    observer,
                    _click: click,
                }
            });
            entries.push(Rc::downgrade(&entry));
            entry
        })
    }
}

impl Drop for DocumentPlacement {
    fn drop(&mut self) {
        if let Some((observer, _)) = &self.observer {
            observer.disconnect();
        }
    }
}

fn press_config(config: Config) -> PressFeedbackConfig {
    PressFeedbackConfig {
        id: config.id,
        label: config.label,
        tooltip: config.tooltip,
        is_icon_only: false,
        is_loading: false,
        is_disabled: false,
    }
}

fn host(root: &DomElement) -> Option<DomElement> {
    root.parent_element()?.closest(HOST).ok().flatten()
}

fn enabled(root: &DomElement) -> bool {
    root.is_connected() && root.closest(BLOCKED).is_ok_and(|node| node.is_none())
}

struct Placement {
    root: DomElement,
    config: RefCell<Config>,
    host: RefCell<Option<DomElement>>,
    attributes: RefCell<Attributes>,
    name: RefCell<Option<Rc<HostName>>>,
    hit: RefCell<Option<TouchHitArea>>,
    is_space_armed: Cell<bool>,
    is_own_click: Cell<bool>,
    surface: RefCell<Option<(String, bool)>>,
}

impl Placement {
    fn is_active(&self) -> bool {
        enabled(&self.root)
            && self
                .root
                .owner_document()
                .and_then(|doc| doc.active_element())
                .as_ref()
                == Some(&self.root)
    }

    fn attr(&self, name: &'static str, value: Option<&str>) {
        self.attributes
            .borrow_mut()
            .set(&self.root, &self.config.borrow(), name, value);
    }

    fn sync_surface(&self) {
        let is_standalone = host(&self.root).is_none();
        let surface = self.surface.borrow();
        let is_pinned = surface.as_ref().is_some_and(|(_, is_pinned)| *is_pinned);
        let pin = if is_pinned { "true" } else { "false" };
        self.attr("aria-expanded", is_standalone.then_some(pin));
        self.attr(
            "aria-controls",
            surface
                .as_ref()
                .filter(|_| is_standalone)
                .map(|(id, _)| id.as_str()),
        );
        let (tip_id, has_description) = {
            let config = self.config.borrow();
            let label = self.root.get_attribute("aria-label");
            (
                format!("{}-tooltip", config.id),
                label.as_deref().map(str::trim) != config.tooltip.as_deref().map(str::trim),
            )
        };
        self.attr(
            "aria-describedby",
            (is_standalone && has_description).then_some(tip_id.as_str()),
        );
        self.attr("data-astryx-tooltip-pinned", Some(pin));
    }

    fn sync_name(&self) {
        let host = self.host.borrow();
        let name = host
            .as_ref()
            .filter(|host| host.is_connected())
            .and_then(|host| {
                let text = normalize(self.config.borrow().tooltip.as_deref().unwrap_or_default());
                if text.is_empty()
                    || host.has_attribute("aria-label")
                    || host.has_attribute("aria-labelledby")
                {
                    return None;
                }
                let view = host.owner_document()?.default_view()?;
                let own = normalize(&content_name(host, &view, &mut Vec::new(), false));
                if format!(" {own} ").contains(&format!(" {text} ")) {
                    return None;
                }
                HostName::hold(host, text)
            });
        self.name.replace(name);
    }
}

#[derive(Default)]
struct Attributes {
    owned: HashMap<&'static str, OwnedAttribute>,
    external: HashSet<&'static str>,
}

struct OwnedAttribute {
    original: Option<String>,
    last: String,
}

impl Attributes {
    fn release_caller_overrides(&mut self, previous: &Config, next: &Config) {
        self.external
            .retain(|name| !caller_owns(previous, name) || caller_owns(next, name));
    }

    fn set(&mut self, root: &DomElement, config: &Config, name: &'static str, value: Option<&str>) {
        if caller_owns(config, name) {
            self.owned.remove(name);
            return;
        }
        if self.external.contains(name) {
            return;
        }
        let current = root.get_attribute(name);
        if self
            .owned
            .get(name)
            .is_some_and(|entry| current.as_deref() != Some(&entry.last))
            || (!self.owned.contains_key(name)
                && current.is_some()
                && (name == "tabindex"
                    || name.starts_with("aria-")
                    || (name == "role" && current.as_deref() != Some("img"))))
        {
            self.owned.remove(name);
            self.external.insert(name);
            return;
        }
        if let Some(value) = value {
            let entry = self.owned.entry(name).or_insert_with(|| OwnedAttribute {
                original: current.clone(),
                last: String::new(),
            });
            value.clone_into(&mut entry.last);
            if current.as_deref() != Some(value) {
                let _ = root.set_attribute(name, value);
            }
        } else if let Some(entry) = self.owned.remove(name) {
            put_attribute(root, name, entry.original.as_deref());
        }
    }

    fn restore(&mut self, root: &DomElement) {
        for (name, entry) in self.owned.drain() {
            if root.get_attribute(name).as_deref() == Some(&entry.last) {
                put_attribute(root, name, entry.original.as_deref());
            }
        }
    }
}

fn caller_owns(config: &Config, name: &str) -> bool {
    config
        .caller_attributes
        .iter()
        .any(|attribute| attribute.eq_ignore_ascii_case(name))
}

fn put_attribute(root: &DomElement, name: &str, value: Option<&str>) {
    if let Some(value) = value {
        let _ = root.set_attribute(name, value);
    } else {
        let _ = root.remove_attribute(name);
    }
}

thread_local! {
    static HOST_NAMES: RefCell<Vec<Weak<HostName>>> = const { RefCell::new(Vec::new()) };
}

struct HostName {
    host: DomElement,
    text: String,
    node: DomElement,
}

impl HostName {
    fn hold(host: &DomElement, text: String) -> Option<Rc<Self>> {
        HOST_NAMES.with_borrow_mut(|entries| {
            entries.retain(|entry| entry.strong_count() != 0);
            if let Some(entry) = entries.iter().filter_map(Weak::upgrade).find(|entry| entry.host == *host && entry.text == text) {
                if entry.node.parent_element().as_ref() != Some(host) { host.append_child(&entry.node).ok()?; }
                return Some(entry);
            }
            let node = host.owner_document()?.create_element("span").ok()?;
            node.set_attribute("data-astryx-status-host-name", "").ok()?;
            node.set_attribute("style", "position:absolute;width:1px;height:1px;padding:0;margin:-1px;overflow:hidden;clip:rect(0,0,0,0);white-space:pre;border:0").ok()?;
            node.set_text_content(Some(&format!(" {text}")));
            host.append_child(&node).ok()?;
            let entry = Rc::new(Self { host: host.clone(), text, node });
            entries.push(Rc::downgrade(&entry));
            Some(entry)
        })
    }
}

impl Drop for HostName {
    fn drop(&mut self) {
        self.node.remove();
    }
}

fn normalize(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn content_name(
    node: &Node,
    view: &Window,
    seen: &mut Vec<DomElement>,
    is_reference: bool,
) -> String {
    if node.node_type() == Node::TEXT_NODE {
        return node.text_content().unwrap_or_default();
    }
    let Some(element) = node.dyn_ref::<DomElement>() else {
        return String::new();
    };
    if seen.contains(element)
        || element
            .matches("[role=tooltip],[data-astryx-status-host-name]")
            .unwrap_or(false)
    {
        return String::new();
    }
    if !is_reference
        && (element.has_attribute("hidden")
            || element.get_attribute("aria-hidden").as_deref() == Some("true")
            || view
                .get_computed_style(element)
                .ok()
                .flatten()
                .is_some_and(|style| {
                    style
                        .get_property_value("display")
                        .is_ok_and(|value| value == "none")
                        || style
                            .get_property_value("visibility")
                            .is_ok_and(|value| value == "hidden")
                }))
    {
        return String::new();
    }
    seen.push(element.clone());
    if let Some(ids) = element.get_attribute("aria-labelledby")
        && let Some(document) = element.owner_document()
    {
        return ids
            .split_whitespace()
            .filter_map(|id| document.get_element_by_id(id))
            .map(|label| content_name(&label, view, seen, true))
            .collect::<Vec<_>>()
            .join(" ");
    }
    if let Some(label) = element.get_attribute("aria-label").or_else(|| {
        (element.local_name() == "img").then(|| element.get_attribute("alt").unwrap_or_default())
    }) {
        return format!(" {label} ");
    }
    let mut result = String::new();
    let mut child = node.first_child();
    while let Some(node) = child {
        result.push_str(&content_name(&node, view, seen, is_reference));
        child = node.next_sibling();
    }
    result
}
