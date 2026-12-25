use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::JsCast;
use web_sys::{
    Document, Element, Event, HtmlElement, KeyboardEvent, MediaQueryList, MouseEvent, PointerEvent,
    Window,
};

use crate::utils::input_stream::InputSubscription;

use super::menu_item_roles::{
    BRANCH, activate_row, disabled, focus, focus_on_hover, has_command_modifier, is_activation,
    level_of, move_within, owns, row_of, rows, visible,
};
use super::menu_platform::{
    InertPeers, Observation, Timer, attr, children, closest, computed, contains, field, flag, hide,
    html, is_open, listen, now, query, query_html, show, style, supports, target,
};

pub(crate) const VISIBILITY: &str = "astryx-sub-menu-visibility";
const BACK: &str = "data-dropdown-back";
const BODY: &str = ":scope > .astryx-dropdown-sub-menu__body";
const CONTROLS: &str =
    ":is(button,input,select,textarea,a[href],[tabindex],[contenteditable=true])";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Entry {
    First,
    Pointer,
    Hover,
}

struct Name {
    node: Element,
    labelled_by: Option<String>,
    label: Option<String>,
}

impl Drop for Name {
    fn drop(&mut self) {
        attr(&self.node, "aria-labelledby", self.labelled_by.as_deref());
        attr(&self.node, "aria-label", self.label.as_deref());
    }
}

struct Level {
    panel: Element,
    list: Element,
    branch: Element,
    is_drilled: bool,
    label: String,
    hover_opened: Cell<Option<f64>>,
    hidden: RefCell<Vec<HtmlElement>>,
    modal: RefCell<Option<(InertPeers, Vec<Name>)>>,
    hide_timer: RefCell<Option<Timer>>,
    closes_on_blur: Cell<bool>,
}

impl Level {
    fn is_modal(&self) -> bool {
        self.list != self.panel
    }

    fn report(&self, open: bool) {
        attr(
            &self.branch,
            "aria-expanded",
            Some(if open { "true" } else { "false" }),
        );
        flag(&self.panel, "data-sub-menu-open", open);
        if let Ok(event) = Event::new(VISIBILITY) {
            let _ = self.panel.dispatch_event(&event);
        }
    }

    fn engage_modal(&self, document: &Document) {
        if !self.is_modal() || self.modal.borrow().is_some() {
            return;
        }
        let names = [&self.panel, &self.list]
            .into_iter()
            .map(|node| {
                let name = Name {
                    node: node.clone(),
                    labelled_by: node.get_attribute("aria-labelledby"),
                    label: node.get_attribute("aria-label"),
                };
                attr(node, "aria-labelledby", None);
                attr(node, "aria-label", Some(&self.label));
                name
            })
            .collect();
        let mut peers = InertPeers::default();
        peers.engage(&self.panel, document);
        *self.modal.borrow_mut() = Some((peers, names));
    }

    fn clear_hide(&self) {
        self.hide_timer.borrow_mut().take();
        self.closes_on_blur.set(false);
    }

    fn close(&self) {
        self.clear_hide();
        self.modal.borrow_mut().take();
        if self.is_drilled {
            flag(&self.panel, "data-dropdown-drilled", false);
            for node in self.hidden.borrow_mut().drain(..) {
                node.set_hidden(false);
                flag(&node, "data-sub-menu-hidden-peer", false);
            }
        } else {
            hide(&self.panel);
        }
        self.report(false);
    }

    fn focus_entry(&self, is_first: bool) {
        let items = if is_first {
            rows(&self.list, true)
                .into_iter()
                .filter(|row| !disabled(row))
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        let row = items
            .iter()
            .find(|row| !row.has_attribute(BACK))
            .or_else(|| items.first());
        focus(row.map_or(&self.list, |row| row.as_ref()));
    }

    fn contains(&self, target: Option<&Element>) -> bool {
        contains(&self.panel, target)
    }
    fn includes_hover(&self, target: Option<&Element>) -> bool {
        self.contains(target) || contains(&self.branch, target)
    }
}

pub(crate) struct SubMenus {
    state: Rc<State>,
    listeners: Vec<InputSubscription>,
    observer: Option<Observation>,
}

struct State {
    surface: Element,
    document: Document,
    view: Window,
    coarse: Option<MediaQueryList>,
    is_coarse: Cell<bool>,
    root: Box<dyn Fn() -> Option<Element>>,
    trigger: Box<dyn Fn() -> Option<Element>>,
    levels: RefCell<Vec<Rc<Level>>>,
    hovered: RefCell<Option<Element>>,
    pending: RefCell<Option<(Element, Timer)>>,
    blur_timer: RefCell<Option<Timer>>,
}

impl SubMenus {
    pub(crate) fn mount(
        surface: Element,
        root: impl Fn() -> Option<Element> + 'static,
        trigger: impl Fn() -> Option<Element> + 'static,
    ) -> Option<Self> {
        let document = surface.owner_document()?;
        let view = document.default_view()?;
        let coarse = view.match_media("(pointer: coarse)").ok().flatten();
        let state = Rc::new(State {
            surface,
            document,
            view,
            coarse,
            is_coarse: Cell::new(false),
            root: Box::new(root),
            trigger: Box::new(trigger),
            levels: Default::default(),
            hovered: Default::default(),
            pending: Default::default(),
            blur_timer: Default::default(),
        });
        let mut controller = Self {
            state: state.clone(),
            listeners: Vec::new(),
            observer: None,
        };
        controller.listen(state.document.as_ref(), "click", true, |state, event| {
            state.click(event)
        });
        controller.listen(state.document.as_ref(), "keydown", true, |state, event| {
            state.branch_key(event)
        });
        for name in ["pointerover", "pointerout"] {
            controller.listen(state.document.as_ref(), name, false, State::hover);
        }
        controller.listen(
            state.surface.as_ref(),
            "pointermove",
            false,
            |state, event| {
                if is_open(&state.surface)
                    && let (Some(pointer), Some(branch)) = (
                        event.dyn_ref::<PointerEvent>(),
                        target(&event).and_then(|node| state.branch_of(&node)),
                    )
                {
                    focus_on_hover(&branch, pointer);
                }
            },
        );
        controller.listen(
            state.surface.as_ref(),
            "mousedown",
            false,
            |state, event| {
                if target(&event)
                    .and_then(|node| state.branch_of(&node))
                    .is_some_and(|row| disabled(&row))
                {
                    event.prevent_default();
                }
            },
        );
        controller.listen(state.surface.as_ref(), "toggle", true, |state, event| {
            state.toggle(event)
        });
        controller.listen(state.surface.as_ref(), "focusin", false, |state, event| {
            let target = target(&event);
            for level in state
                .levels
                .borrow()
                .iter()
                .filter(|level| level.contains(target.as_ref()))
            {
                level.engage_modal(&state.document);
            }
        });
        controller.listen(state.surface.as_ref(), "focusout", false, |state, _| {
            state.focus_out()
        });
        let weak = Rc::downgrade(&state);
        controller.observer = Observation::new(&state.view, move || {
            if let Some(state) = weak.upgrade() {
                state.sync();
            }
        });
        if let Some(observer) = &controller.observer {
            observer.watch(
                &state.surface,
                true,
                true,
                &["aria-disabled", "data-sub-menu-width"],
            );
        }
        Some(controller)
    }

    fn listen(
        &mut self,
        target: &web_sys::EventTarget,
        name: &str,
        is_capture: bool,
        callback: impl Fn(&Rc<State>, Event) + 'static,
    ) {
        let state = Rc::downgrade(&self.state);
        self.listeners
            .extend(listen(target, name, is_capture, false, move |event| {
                if let Some(state) = state.upgrade() {
                    callback(&state, event);
                }
            }));
    }

    pub(crate) fn menu_opened(&self) {
        self.state.is_coarse.set(
            self.state
                .coarse
                .as_ref()
                .is_some_and(MediaQueryList::matches),
        );
    }

    pub(crate) fn close_levels(&self) {
        self.state.close_levels(0);
    }

    pub(crate) fn active_list(&self) -> Option<Element> {
        let levels = self.state.levels.borrow();
        levels
            .iter()
            .take_while(|level| level.is_drilled)
            .last()
            .map(|level| level.list.clone())
            .or_else(|| (self.state.root)())
    }

    pub(crate) fn close_flyouts(&self) {
        let depth = self
            .state
            .levels
            .borrow()
            .iter()
            .position(|level| !level.is_drilled);
        if let Some(depth) = depth {
            self.state.close_levels(depth);
        }
    }

    pub(crate) fn handle_key(&self, event: &KeyboardEvent) -> bool {
        self.state.handle_key(event)
    }

    pub(crate) fn handle_back(&self, row: &Element) -> bool {
        if !row.has_attribute(BACK) {
            return false;
        }
        let list = level_of(row);
        let level = self
            .state
            .levels
            .borrow()
            .iter()
            .find(|level| Some(&level.list) == list.as_ref())
            .cloned();
        if let Some(level) = level {
            self.state.close_level(&level, true);
            true
        } else {
            false
        }
    }
}

impl Drop for SubMenus {
    fn drop(&mut self) {
        self.listeners.clear();
        self.observer.take();
        self.state.blur_timer.borrow_mut().take();
        self.close_levels();
    }
}

impl State {
    fn branch_of(&self, node: &Element) -> Option<Element> {
        owns(&self.surface, node)
            .then(|| closest(node, BRANCH))
            .flatten()
    }

    fn panel_of(&self, branch: &Element) -> Option<Element> {
        self.document
            .get_element_by_id(&branch.get_attribute("aria-controls")?)
    }

    fn drills(&self, panel: &Element) -> bool {
        match panel.get_attribute("data-dropdown-sub-menu").as_deref() {
            Some("drill-in") => true,
            Some("adaptive") => {
                self.surface.has_attribute("data-menu-sheet") || self.is_coarse.get()
            }
            _ => false,
        }
    }

    fn close_levels(&self, depth: usize) {
        self.pending.borrow_mut().take();
        loop {
            let next = {
                let mut levels = self.levels.borrow_mut();
                if levels.len() <= depth {
                    return;
                }
                levels.pop()
            };
            if let Some(level) = next {
                level.close();
            }
        }
    }

    fn close_level(&self, level: &Level, restores_focus: bool) {
        let depth = self
            .levels
            .borrow()
            .iter()
            .position(|item| item.panel == level.panel);
        let Some(depth) = depth else {
            return;
        };
        self.close_levels(depth);
        if restores_focus {
            focus(&level.branch);
        }
    }

    fn set_width(&self, panel: &Element) {
        let value = panel
            .get_attribute("data-sub-menu-width")
            .unwrap_or_default();
        let mut width = value.trim().to_owned();
        let mut parts = width.split('.');
        let digits =
            |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
        if parts.next().is_some_and(digits)
            && parts.next().is_none_or(digits)
            && parts.next().is_none()
        {
            width.push_str("px");
        }
        style(panel, "--_sub-menu-width", None);
        style(panel, "--_sub-menu-inline-size", None);
        if width.is_empty() {
            return;
        }
        if supports(
            &self.view,
            "min-inline-size",
            &format!("min({width}, 100dvi)"),
        ) {
            style(panel, "--_sub-menu-width", Some(&width));
        } else if supports(&self.view, "inline-size", &width) {
            style(panel, "--_sub-menu-inline-size", Some(&width));
        }
    }

    fn open_branch(&self, branch: &Element, mode: Entry) {
        if !is_open(&self.surface) || disabled(branch) || !visible(branch, true) {
            return;
        }
        let (Some(panel), Some(parent)) = (self.panel_of(branch), level_of(branch)) else {
            return;
        };
        if !contains(&parent, Some(&panel)) {
            return;
        }
        let (depth, parent_branch, current) = {
            let levels = self.levels.borrow();
            let parent_index = levels.iter().position(|level| level.list == parent);
            if parent_index.is_none() && (self.root)().as_ref() != Some(&parent) {
                return;
            }
            let depth = parent_index.map_or(0, |index| index + 1);
            (
                depth,
                parent_index.map(|index| levels[index].branch.clone()),
                levels.get(depth).cloned(),
            )
        };
        if let Some(current) = current {
            if current.panel == panel {
                if mode != Entry::Hover {
                    if mode == Entry::First
                        || current
                            .hover_opened
                            .get()
                            .is_some_and(|opened| now(&self.view) - opened < 500.0)
                    {
                        current.hover_opened.set(None);
                        current.focus_entry(true);
                    } else {
                        self.close_level(&current, true);
                    }
                }
                return;
            }
            if mode == Entry::Hover
                && current.is_modal()
                && current.contains(self.document.active_element().as_ref())
            {
                return;
            }
        }
        self.close_levels(depth);
        let Some(list) = list_for(&panel) else {
            return;
        };
        let is_drilled = self.drills(&panel);
        let level = Rc::new(Level {
            panel: panel.clone(),
            list,
            branch: branch.clone(),
            is_drilled,
            label: accessible_label(branch),
            hover_opened: Cell::new((mode == Entry::Hover).then(|| now(&self.view))),
            hidden: Default::default(),
            modal: Default::default(),
            hide_timer: Default::default(),
            closes_on_blur: Cell::new(false),
        });
        if is_drilled {
            let back_root = if level.is_modal() {
                Some(level.list.clone())
            } else {
                query(&panel, BODY)
            };
            if let Some(back) =
                back_root.and_then(|root| query(&root, ":scope > [data-dropdown-back]"))
            {
                let label = parent_branch
                    .or_else(|| (self.trigger)())
                    .as_ref()
                    .map(accessible_label)
                    .unwrap_or_default();
                let text = if label.is_empty() {
                    back.get_attribute("data-back-label").unwrap_or_default()
                } else {
                    back.get_attribute("data-back-to")
                        .unwrap_or_default()
                        .replace("{parent}", &label)
                };
                back.set_text_content(Some(&text));
            }
            // Keep the Dioxus subtree mounted; hide only peers on the path.
            let mut node = panel.clone();
            while node != parent {
                let Some(container) = node.parent_element() else {
                    break;
                };
                for peer in children(&container).filter(|peer| peer != &node) {
                    if let Some(peer) = html(&peer).filter(|peer| !peer.hidden()) {
                        peer.set_hidden(true);
                        flag(peer, "data-sub-menu-hidden-peer", true);
                        level.hidden.borrow_mut().push(peer.clone());
                    }
                }
                node = container;
            }
            flag(&panel, "data-dropdown-drilled", true);
        } else {
            self.set_width(&panel);
            if !show(&panel, branch) {
                return;
            }
        }
        self.levels.borrow_mut().push(level.clone());
        level.report(true);
        if mode != Entry::Hover {
            level.focus_entry(mode != Entry::Pointer || !is_drilled);
        }
        if level.contains(self.document.active_element().as_ref()) {
            level.engage_modal(&self.document);
        }
    }

    fn hover(self: &Rc<Self>, event: Event) {
        let Some(pointer) = event.dyn_ref::<PointerEvent>() else {
            return;
        };
        if !is_open(&self.surface) || pointer.pointer_type() != "mouse" {
            return;
        }
        let target = target(&event);
        let hovered = if event.type_() == "pointerout" {
            pointer
                .related_target()
                .and_then(|node| node.dyn_into().ok())
        } else {
            target.clone()
        };
        *self.hovered.borrow_mut() = hovered.clone();
        let levels = self.levels.borrow().clone();
        for level in levels.into_iter().filter(|level| !level.is_drilled) {
            if level.includes_hover(hovered.as_ref()) {
                level.clear_hide();
            } else if level.includes_hover(target.as_ref())
                && level.hide_timer.borrow().is_none()
                && !level.closes_on_blur.get()
            {
                let weak = Rc::downgrade(self);
                let pending_level = Rc::downgrade(&level);
                let delay = delay(&level.panel, "data-sub-menu-hide-delay");
                *level.hide_timer.borrow_mut() = Timer::new(&self.view, delay, move || {
                    let (Some(state), Some(level)) = (weak.upgrade(), pending_level.upgrade())
                    else {
                        return;
                    };
                    level.hide_timer.borrow_mut().take();
                    let is_inside = level.contains(state.document.active_element().as_ref());
                    if level.is_modal() && is_inside {
                        level.closes_on_blur.set(true);
                    } else {
                        state.close_level(&level, is_inside);
                    }
                });
            }
        }
        let branch = hovered.and_then(|node| self.branch_of(&node));
        if self.pending.borrow().as_ref().map(|(branch, _)| branch) == branch.as_ref() {
            return;
        }
        self.pending.borrow_mut().take();
        let Some(branch) = branch.filter(|branch| !disabled(branch)) else {
            return;
        };
        let Some(panel) = self.panel_of(&branch).filter(|panel| {
            !self.drills(panel)
                && !self
                    .levels
                    .borrow()
                    .iter()
                    .any(|level| &level.panel == panel)
        }) else {
            return;
        };
        let weak = Rc::downgrade(self);
        let pending_branch = branch.clone();
        if let Some(timer) = Timer::new(
            &self.view,
            delay(&panel, "data-sub-menu-delay"),
            move || {
                let Some(state) = weak.upgrade() else {
                    return;
                };
                state.pending.borrow_mut().take();
                let hovered = state
                    .hovered
                    .borrow()
                    .as_ref()
                    .and_then(|node| state.branch_of(node));
                if hovered.as_ref() == Some(&pending_branch) {
                    state.open_branch(&pending_branch, Entry::Hover);
                }
            },
        ) {
            *self.pending.borrow_mut() = Some((branch, timer));
        }
    }

    fn click(&self, event: Event) {
        let Some(mouse) = event.dyn_ref::<MouseEvent>() else {
            return;
        };
        if !is_open(&self.surface) || mouse.button() != 0 {
            return;
        }
        let Some(branch) = target(&event).and_then(|node| self.branch_of(&node)) else {
            return;
        };
        if disabled(&branch) {
            event.prevent_default();
            event.stop_propagation();
        } else {
            self.open_branch(
                &branch,
                if mouse.detail() == 0 {
                    Entry::First
                } else {
                    Entry::Pointer
                },
            );
        }
    }

    fn branch_key(&self, event: Event) {
        let Some(key) = event.dyn_ref::<KeyboardEvent>() else {
            return;
        };
        if !is_open(&self.surface) || key.is_composing() || has_command_modifier(key) {
            return;
        }
        let Some(branch) = target(&event).and_then(|node| self.branch_of(&node)) else {
            return;
        };
        if key.key() != forward_key(&branch) && !is_activation(key) {
            return;
        }
        event.prevent_default();
        event.stop_propagation();
        if !key.repeat() {
            self.open_branch(&branch, Entry::First);
        }
    }

    fn handle_key(&self, event: &KeyboardEvent) -> bool {
        if !is_open(&self.surface) || event.default_prevented() || event.is_composing() {
            return false;
        }
        let Some(target) = target(event).filter(|target| owns(&self.surface, target)) else {
            return false;
        };
        let levels = self.levels.borrow().clone();
        let Some(deepest) = levels.last() else {
            return false;
        };
        let current = levels.iter().rfind(|level| level.contains(Some(&target)));
        let list = level_of(&target);
        let row = row_of(&self.surface, &target);
        let key = event.key();
        if key == "Escape" {
            event.prevent_default();
            self.close_level(deepest, true);
            return true;
        }
        if let Some(current) = current
            && list.as_ref() == Some(&current.list)
            && key
                == if forward_key(&current.list) == "ArrowLeft" {
                    "ArrowRight"
                } else {
                    "ArrowLeft"
                }
        {
            event.prevent_default();
            self.close_level(current, true);
            return true;
        }
        if key == "Tab" {
            let Some((index, modal)) = levels
                .iter()
                .enumerate()
                .rfind(|(_, level)| level.is_modal() && level.contains(Some(&target)))
            else {
                return false;
            };
            let from_nested = current.is_some_and(|level| !Rc::ptr_eq(level, modal));
            self.close_levels(index + 1);
            if let Some(body) = query(&modal.panel, BODY) {
                let stops = tab_stops(&body, &modal.list, ":scope > [data-sub-menu-region=");
                tab_within(
                    event,
                    &target,
                    &stops,
                    &modal.list,
                    from_nested || contains(&modal.list, Some(&target)),
                    !from_nested
                        && modal.list.contains(
                            self.document
                                .active_element()
                                .as_ref()
                                .map(|node| node.as_ref()),
                        ),
                );
            }
            return true;
        }
        let Some(current) = current else {
            return false;
        };
        if list.as_ref() != Some(&current.list) {
            return true;
        }
        if is_activation(event) {
            activate_row(row.as_ref(), event);
            return true;
        }
        move_within(event, &current.list, row.as_ref(), |row| {
            accessible_label(row)
        })
    }

    fn toggle(&self, event: Event) {
        if field(event.as_ref(), "newState").as_string().as_deref() != Some("closed") {
            return;
        }
        let Some(target) = target(&event) else {
            return;
        };
        if target == self.surface {
            if !is_open(&self.surface) {
                self.close_levels(0);
            }
        } else if !is_open(&target) {
            let level = self
                .levels
                .borrow()
                .iter()
                .find(|level| !level.is_drilled && level.panel == target)
                .cloned();
            if let Some(level) = level {
                self.close_level(
                    &level,
                    level.contains(self.document.active_element().as_ref()),
                );
            }
        }
    }

    fn focus_out(self: &Rc<Self>) {
        if !self
            .levels
            .borrow()
            .iter()
            .any(|level| level.closes_on_blur.get())
        {
            return;
        }
        let weak = Rc::downgrade(self);
        *self.blur_timer.borrow_mut() = Timer::new(&self.view, 0, move || {
            let Some(state) = weak.upgrade() else {
                return;
            };
            let active = state.document.active_element();
            let level = state
                .levels
                .borrow()
                .iter()
                .find(|level| level.closes_on_blur.get() && !level.contains(active.as_ref()))
                .cloned();
            if let Some(level) = level {
                state.close_level(&level, false);
            }
        });
    }

    fn sync(&self) {
        let level = self
            .levels
            .borrow()
            .iter()
            .find(|level| {
                !owns(&self.surface, &level.branch)
                    || !level.panel.is_connected()
                    || disabled(&level.branch)
                    || list_for(&level.panel).as_ref() != Some(&level.list)
            })
            .cloned();
        if let Some(level) = level {
            self.close_level(
                &level,
                level.contains(self.document.active_element().as_ref()),
            );
        }
        for level in self
            .levels
            .borrow()
            .iter()
            .filter(|level| !level.is_drilled)
        {
            self.set_width(&level.panel);
        }
    }
}

fn delay(panel: &Element, name: &str) -> i32 {
    panel
        .get_attribute(name)
        .and_then(|value| value.trim().parse::<f64>().ok())
        .unwrap_or_default() as i32
}

fn list_for(panel: &Element) -> Option<Element> {
    if panel.get_attribute("role").as_deref() == Some("dialog") {
        query(panel, BODY).and_then(|body| query(&body, ":scope > [role=menu]"))
    } else {
        Some(panel.clone())
    }
}

fn forward_key(node: &Element) -> &'static str {
    if computed(node, "direction").as_deref() == Some("rtl") {
        "ArrowLeft"
    } else {
        "ArrowRight"
    }
}

fn accessible_label(node: &Element) -> String {
    let referenced = node
        .get_attribute("aria-labelledby")
        .into_iter()
        .flat_map(|ids| {
            ids.split_whitespace()
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .filter_map(|id| {
            node.owner_document()?
                .get_element_by_id(&id)?
                .text_content()
        })
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    if !referenced.is_empty() {
        return referenced;
    }
    if let Some(label) = node
        .get_attribute("aria-label")
        .map(|label| label.trim().to_owned())
        .filter(|label| !label.is_empty())
    {
        return label;
    }
    query(node, ".astryx-item__label")
        .as_ref()
        .unwrap_or(node)
        .text_content()
        .unwrap_or_default()
        .trim()
        .to_owned()
}

pub(super) fn tab_stops(surface: &Element, list: &Element, region: &str) -> Vec<Element> {
    let controls = |name| {
        query_html(surface, &format!("{region}\"{name}\"] {CONTROLS}"))
            .into_iter()
            .filter(|node| node.tab_index() >= 0 && !disabled(node) && visible(node, true))
            .map(|node| -> Element { node.into() })
    };
    controls("header")
        .chain(std::iter::once(list.clone()))
        .chain(controls("footer"))
        .collect()
}

pub(super) fn tab_within(
    event: &KeyboardEvent,
    target: &Element,
    stops: &[Element],
    list: &Element,
    is_from_menu: bool,
    stays_on_only_stop: bool,
) {
    let fallback = stops
        .iter()
        .position(|stop| stop == list)
        .unwrap_or_default();
    let index = if is_from_menu {
        fallback
    } else {
        stops
            .iter()
            .position(|stop| contains(stop, Some(target)))
            .unwrap_or(fallback)
    };
    event.prevent_default();
    if stops.is_empty() || (stops.len() == 1 && stays_on_only_stop) {
        return;
    }
    let step = if event.shift_key() {
        stops.len() - 1
    } else {
        1
    };
    focus(&stops[(index + step) % stops.len()]);
}
