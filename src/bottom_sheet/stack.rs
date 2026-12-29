use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::rc::{Rc, Weak};

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{CssStyleDeclaration, Document, Element, HtmlElement, Node, Window};

use super::host::{
    Presentation, Sheet, closest, computed, contains, event_element, focus, has_rects, matches,
    property, set_property,
};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use crate::utils::node_type::{is_element, is_node};

const LOCK: &str = "data-astryx-sheet-lock";
const DEPTH: &str = "data-sheet-depth";
const DIMMER: &str = "data-sheet-dimmer";
const OPENER: &str = "button,a[href],input,select,textarea,[tabindex]";
const ATTRIBUTES: &[&str] = &[
    "data-open",
    "data-scrim",
    "data-height",
    "data-snap-points",
    "open",
    "popover",
    "hidden",
    "class",
    "style",
];

#[wasm_bindgen]
extern "C" {
    type MutationObserver;
    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Document, options: &Object)
    -> Result<(), JsValue>;
    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);
}

thread_local! {
    static STACKS: RefCell<Vec<Weak<Stack>>> = const { RefCell::new(Vec::new()) };
}

type Sheets = Vec<Rc<Sheet>>;

#[derive(Default)]
struct Stacks {
    modal: Sheets,
    nonmodal: Sheets,
}

struct Changes {
    out: Sheets,
    incoming: Sheets,
}

impl Changes {
    fn between(stack: &[Rc<Sheet>], eligible: &[Rc<Sheet>], mode: Presentation) -> Self {
        let out = stack
            .iter()
            .filter(|sheet| !includes(eligible, sheet) || requested_mode(sheet) != mode)
            .cloned()
            .collect();
        let incoming = eligible
            .iter()
            .filter(|sheet| requested_mode(sheet) == mode && !includes(stack, sheet))
            .cloned()
            .collect();
        Self { out, incoming }
    }

    fn apply(&self, previous: &[Rc<Sheet>]) -> Sheets {
        previous
            .iter()
            .filter(|sheet| !includes(&self.out, sheet))
            .chain(&self.incoming)
            .cloned()
            .collect()
    }

    fn is_empty(&self) -> bool {
        self.out.is_empty() && self.incoming.is_empty()
    }
}

struct Press {
    target: Element,
    time: f64,
}

pub(super) struct Stack {
    document: Document,
    view: Window,
    members: RefCell<Sheets>,
    stacks: RefCell<Stacks>,
    // Oldest first in opening order, not document order. This includes other native dialogs.
    presented: RefCell<Vec<Element>>,
    last_press: RefCell<Option<Press>>,
    state_batches: RefCell<Vec<(Element, u64)>>,
    mutation_batch: Cell<u64>,
    frame: Cell<Option<i32>>,
    sync_callback: Closure<dyn Fn()>,
    bindings: RefCell<Option<Bindings>>,
}

impl Stack {
    pub(super) fn for_document(document: &Document, view: &Window) -> Result<Rc<Self>, JsValue> {
        let existing = STACKS.with_borrow(|stacks| {
            stacks
                .iter()
                .filter_map(Weak::upgrade)
                .find(|stack| stack.document == *document)
        });
        if let Some(stack) = existing {
            return Ok(stack);
        }
        let stack = Rc::new_cyclic(|owner: &Weak<Self>| {
            let owner = owner.clone();
            Self {
                document: document.clone(),
                view: view.clone(),
                members: RefCell::default(),
                stacks: RefCell::default(),
                presented: RefCell::default(),
                last_press: RefCell::default(),
                state_batches: RefCell::default(),
                mutation_batch: Cell::new(0),
                frame: Cell::new(None),
                sync_callback: Closure::own_aborting(move || {
                    if let Some(stack) = owner.upgrade() {
                        stack.sync();
                    }
                }),
                bindings: RefCell::default(),
            }
        });
        *stack.bindings.borrow_mut() = Some(Bindings::attach(&stack)?);
        STACKS.with_borrow_mut(|stacks| {
            stacks.retain(|stack| stack.strong_count() != 0);
            stacks.push(Rc::downgrade(&stack));
        });
        Ok(stack)
    }

    pub(super) fn add(&self, sheet: Rc<Sheet>) {
        self.members.borrow_mut().push(sheet);
        self.schedule();
    }

    pub(super) fn remove(&self, sheet: &Sheet) {
        self.members
            .borrow_mut()
            .retain(|member| !same(member, sheet));
        sheet.detach();
        clear_depth(sheet);
        let is_empty = self.members.borrow().is_empty();
        if is_empty {
            let stacks = self.stacks.take();
            if let Some(first) = stacks.modal.first() {
                restore_final(first);
            }
            self.stop();
        } else {
            self.schedule();
        }
    }

    fn stop(&self) {
        let Some(bindings) = self.bindings.take() else {
            return;
        };
        drop(bindings);
        STACKS.with_borrow_mut(|stacks| stacks.retain(|stack| !std::ptr::eq(stack.as_ptr(), self)));
        if let Some(frame) = self.frame.take() {
            let _ = self.view.cancel_animation_frame(frame);
        }
        if let Some(root) = self.document.document_element() {
            let _ = root.remove_attribute(LOCK);
        }
    }

    pub(super) fn schedule(&self) {
        if self.frame.get().is_none() {
            self.frame.set(
                self.view
                    .request_animation_frame(self.sync_callback.as_ref().unchecked_ref())
                    .ok(),
            );
        }
    }

    pub(super) fn mark_modal(&self, host: &Element) {
        let mut presented = self.presented.borrow_mut();
        if !presented.contains(host) {
            presented.push(host.clone());
        }
    }

    pub(super) fn forget_modal(&self, host: &Element) {
        self.presented.borrow_mut().retain(|modal| modal != host);
    }

    fn refresh_modals(&self) {
        self.presented
            .borrow_mut()
            .retain(|host| host.is_connected() && matches(host, ":modal"));
        if let Ok(nodes) = self.document.query_selector_all("dialog[open]:modal") {
            for node in (0..nodes.length())
                .filter_map(|index| nodes.item(index))
                .map(JsCast::unchecked_into::<Element>)
            {
                self.mark_modal(&node);
            }
        }
    }

    fn top_native_modal(&self) -> Option<Element> {
        self.presented
            .borrow()
            .iter()
            .rfind(|host| host.has_attribute("open") && !host.has_attribute("data-sheet-exiting"))
            .cloned()
    }

    fn has_unrelated_modal(&self, sheet: &Sheet) -> bool {
        self.top_native_modal()
            .is_some_and(|top| top != sheet.root && !contains(&top, Some(&sheet.root)))
    }

    pub(super) fn can_interact(&self, sheet: &Sheet) -> bool {
        self.can_interact_in(&self.stacks.borrow(), sheet)
    }

    fn can_interact_in(&self, stacks: &Stacks, sheet: &Sheet) -> bool {
        !sheet.is_exiting()
            && sheet
                .presentation()
                .is_some_and(|mode| mode != Presentation::Blocked)
            && !self.has_unrelated_modal(sheet)
            && if includes(&stacks.modal, sheet) {
                stacks.modal.last().is_some_and(|top| same(top, sheet))
            } else {
                includes(&stacks.nonmodal, sheet)
            }
    }

    pub(super) fn is_top_nonmodal(&self, sheet: &Sheet) -> bool {
        let stacks = self.stacks.borrow();
        stacks
            .nonmodal
            .iter()
            .rfind(|member| self.can_interact_in(&stacks, member))
            .is_some_and(|top| same(top, sheet))
    }

    pub(super) fn sync_stack(&self) {
        let stacks = self.stacks.borrow();
        let modal = &stacks.modal;
        for (index, sheet) in modal.iter().enumerate() {
            let depth = (modal.len() - 1 - index).min(2).to_string();
            if sheet.root.get_attribute(DEPTH).as_deref() != Some(&depth) {
                let _ = sheet.root.set_attribute(DEPTH, &depth);
            }
            toggle(&sheet.root, DIMMER, index == 0);
        }
        if let (Some(bottom), Some(top)) = (modal.first(), modal.last()) {
            let style = bottom.root.unchecked_ref::<HtmlElement>().style();
            let opacity = top.scrim_opacity().to_string();
            if style
                .get_property_value("--_sheet-scrim-opacity")
                .ok()
                .as_deref()
                != Some(&opacity)
            {
                let _ = style.set_property("--_sheet-scrim-opacity", &opacity);
            }
        }
        let has_modal_exit = self.members.borrow().iter().any(|sheet| {
            sheet.panel.is_drag_exiting() && sheet.presentation() == Some(Presentation::Modal)
        });
        if let Some(root) = self.document.document_element() {
            toggle(&root, LOCK, !modal.is_empty() || has_modal_exit);
        }
    }

    pub(super) fn finish_drag_exit(
        &self,
        sheet: &Sheet,
        had_focus: bool,
        return_from: Option<&Sheet>,
    ) {
        let was_modal = sheet.presentation() == Some(Presentation::Modal);
        sheet.hide();
        clear_depth(sheet);
        if was_modal {
            let revealed = self
                .stacks
                .borrow()
                .modal
                .iter()
                .rev()
                .find(|member| !same(member, sheet) && member.requested())
                .cloned();
            self.restore_modal_focus(revealed.as_deref(), sheet, return_from.unwrap_or(sheet));
        } else if had_focus {
            restore_final(sheet);
        }
        self.schedule();
    }

    fn eligible(&self, sheet: &Sheet) -> bool {
        if !sheet.requested() {
            return false;
        }
        let mut next = Some(sheet.root.clone());
        while let Some(node) = next {
            let is_sheet = matches(&node, "dialog[data-astryx-sheet]");
            let style = property(node.as_ref(), "style");
            let is_inline_hidden = style.is_object()
                && style
                    .unchecked_ref::<CssStyleDeclaration>()
                    .get_property_value("display")
                    .ok()
                    .as_deref()
                    == Some("none");
            if node.has_attribute("hidden")
                || is_inline_hidden
                || (is_sheet && node.get_attribute("data-open").as_deref() != Some("true"))
                || (!is_sheet && computed(&self.view, &node, "display") == "none")
                || computed(&self.view, &node, "content-visibility") == "hidden"
            {
                return false;
            }
            next = node.parent_element();
        }
        true
    }

    fn now(&self) -> f64 {
        let perf = property(self.view.as_ref(), "performance");
        property(&perf, "now")
            .dyn_into::<Function>()
            .ok()
            .and_then(|now| now.call0(&perf).ok())
            .and_then(|now| now.as_f64())
            .unwrap_or_default()
    }

    fn recent_press(&self) -> Option<Element> {
        let time = self.now();
        self.last_press
            .borrow()
            .as_ref()
            .filter(|press| time - press.time < 500.0)
            .map(|press| press.target.clone())
    }

    fn is_replacement(
        &self,
        stack: &[Rc<Sheet>],
        changes: &Changes,
        driver: Option<&Element>,
    ) -> bool {
        let ([from], [to]) = (changes.out.as_slice(), changes.incoming.as_slice()) else {
            return false;
        };
        let batch = self.batch(&from.root);
        stack.last().is_some_and(|top| same(top, from))
            && batch.is_some()
            && batch == self.batch(&to.root)
            && !from.attr_is("data-open", "true")
            && !contains(&from.root, Some(&to.root))
            && contains(&from.root, driver)
    }

    fn batch(&self, host: &Element) -> Option<u64> {
        self.state_batches
            .borrow()
            .iter()
            .find_map(|(node, batch)| (node == host).then_some(*batch))
    }

    fn sync(&self) {
        self.frame.set(None);
        self.refresh_modals();
        let members = self.members.borrow().clone();
        let mut eligible = members
            .iter()
            .filter(|sheet| self.eligible(sheet))
            .cloned()
            .collect::<Vec<_>>();
        let batch = self.mutation_batch.get();
        eligible.sort_by(|a, b| {
            self.batch(&a.root)
                .unwrap_or(batch)
                .cmp(&self.batch(&b.root).unwrap_or(batch))
                .then_with(|| tree_order(&a.root, &b.root))
        });
        let (old_modal, old_nonmodal) = {
            let stacks = self.stacks.borrow();
            (stacks.modal.clone(), stacks.nonmodal.clone())
        };
        let modal = Changes::between(&old_modal, &eligible, Presentation::Modal);
        let nonmodal = Changes::between(&old_nonmodal, &eligible, Presentation::Nonmodal);
        let is_single_change = modal.out.len() + nonmodal.out.len() == 1
            && modal.incoming.len() + nonmodal.incoming.len() == 1;
        let recent_press = self.recent_press();
        let active = self.document.active_element();
        let driver = recent_press.as_ref().or(active.as_ref());
        let replace_modal = is_single_change && self.is_replacement(&old_modal, &modal, driver);
        let replace_nonmodal =
            is_single_change && self.is_replacement(&old_nonmodal, &nonmodal, driver);
        let retained_modal = replace_modal && can_retain(&modal.out[0]);
        let retained_nonmodal = replace_nonmodal && can_retain(&nonmodal.out[0]);
        let closed_top = old_modal.last().filter(|sheet| includes(&modal.out, sheet));
        let closed_nonmodal = nonmodal
            .out
            .iter()
            .find(|sheet| contains(&sheet.root, active.as_ref()));
        let opener = recent_press
            .as_ref()
            .and_then(|target| closest(target, OPENER))
            .or(active);
        let top_remaining = old_modal
            .iter()
            .rposition(|sheet| !includes(&modal.out, sheet));
        self.state_batches.borrow_mut().clear();

        for sheet in &members {
            if !sheet.is_exiting() {
                sheet.gestures.reconcile_dismissal(sheet);
                continue;
            }
            // show() cancels a reopened release after prepare_opening has kept
            // its original focus-return owner; it is not a fresh page opening.
            if sheet.panel.is_drag_exiting() && includes(&eligible, sheet) {
                continue;
            }
            let stack_changed = if sheet.presentation() == Some(Presentation::Modal) {
                !modal.out.is_empty()
            } else {
                !nonmodal.out.is_empty()
            };
            if stack_changed
                || !sheet.root.is_connected()
                || sheet.requested()
                || !has_rects(&sheet.root)
            {
                sheet.hide();
            }
        }
        if !retained_nonmodal {
            for sheet in nonmodal.out.iter().rev() {
                if !sheet.exit_drag(Rc::downgrade(sheet)) {
                    sheet.hide();
                }
            }
        }
        // Close covered dialogs before the active one so focus cannot land in a lower closing sheet.
        for (index, sheet) in old_modal
            .iter()
            .enumerate()
            .filter(|(_, sheet)| includes(&modal.out, sheet))
        {
            if retained_modal {
                continue;
            }
            if top_remaining.is_some_and(|top| top > index)
                && !sheet.requested()
                && sheet.root.is_connected()
            {
                sheet.exit_covered();
            } else if !sheet.exit_drag(Rc::downgrade(&modal.out[0])) {
                sheet.hide();
            }
        }
        let new_modal = modal.apply(&old_modal);
        let new_nonmodal = nonmodal.apply(&old_nonmodal);
        *self.stacks.borrow_mut() = Stacks {
            modal: new_modal.clone(),
            nonmodal: new_nonmodal.clone(),
        };
        self.sync_stack();

        for sheet in &modal.incoming {
            let previous = replace_modal.then(|| modal.out[0].as_ref());
            prepare_opening(sheet, previous, opener.as_ref());
            let should_animate =
                previous.is_some() || sheet.has_presented.get() || !sheet.was_initially_requested;
            sheet.show(Presentation::Modal);
            if let Some(previous) = previous.filter(|_| retained_modal) {
                previous.exit_to(sheet);
            }
            if should_animate {
                sheet.enter();
            }
        }
        for sheet in &new_nonmodal {
            let is_incoming = includes(&nonmodal.incoming, sheet);
            let previous = (replace_nonmodal && is_incoming).then(|| nonmodal.out[0].as_ref());
            if is_incoming {
                prepare_opening(sheet, previous, opener.as_ref());
            }
            let blocked = self.has_unrelated_modal(sheet);
            let mode = if blocked {
                Presentation::Blocked
            } else {
                Presentation::Nonmodal
            };
            let did_show = sheet.show(mode);
            if let Some(previous) = previous.filter(|_| retained_nonmodal) {
                previous.exit_to(sheet);
            }
            if did_show && !blocked && (previous.is_some() || !sheet.was_initially_requested) {
                sheet.enter();
            }
        }
        if modal.incoming.is_empty() {
            if let Some(closed_top) = closed_top.filter(|sheet| !sheet.panel.is_drag_exiting()) {
                self.restore_modal_focus(
                    new_modal.last().map(Rc::as_ref),
                    closed_top,
                    &modal.out[0],
                );
            } else if let Some(closed) =
                closed_nonmodal.filter(|sheet| !replace_nonmodal && !sheet.panel.is_drag_exiting())
            {
                restore_final(closed);
            }
        }
        for sheet in old_modal.iter().chain(&old_nonmodal) {
            if sheet.is_attached() && !sheet.panel.is_drag_exiting() && !includes(&new_modal, sheet)
            {
                clear_depth(sheet);
            }
        }
        for sheet in new_modal.iter().chain(&new_nonmodal) {
            sheet.panel.update_keyboard(sheet);
            sheet.update_close_watcher();
        }
        if !modal.is_empty() || !nonmodal.is_empty() {
            self.last_press.take();
        }
    }

    fn restore_modal_focus(
        &self,
        revealed: Option<&Sheet>,
        closed_top: &Sheet,
        first_closed: &Sheet,
    ) {
        let Some(revealed) = revealed else {
            restore_final(first_closed);
            return;
        };
        let mut top = self.top_native_modal();
        // A native close request can close a nested dialog group. Never cover an unrelated modal.
        if !revealed.root.has_attribute("open") && top.is_none() {
            revealed.show(Presentation::Modal);
            top = self.top_native_modal();
        }
        let opener = closed_top.opener.borrow().clone();
        if let Some(top) = top.filter(|top| *top != revealed.root) {
            if contains(&top, opener.as_ref()) {
                focus(opener.as_ref());
            }
        } else {
            let owns_opener = contains(&revealed.root, opener.as_ref());
            if owns_opener {
                focus(opener.as_ref());
            }
            if !owns_opener || self.document.active_element() != opener {
                focus(Some(&revealed.panel.element));
            }
        }
    }

    fn mutations(&self, records: Array) {
        let batch = self.mutation_batch.get().wrapping_add(1);
        self.mutation_batch.set(batch);
        let members = self.members.borrow().clone();
        let mut should_schedule = false;
        let mut has_native_change = false;
        for record in records.iter() {
            let attribute = property(&record, "attributeName").as_string();
            let target = property(&record, "target");
            if property(&record, "type").as_string().as_deref() == Some("childList") {
                if is_node(&target) {
                    let node = target.unchecked_ref::<Node>();
                    should_schedule |= members.iter().any(|sheet| {
                        !sheet.root.is_connected() || node.contains(Some(&sheet.root))
                    });
                }
                continue;
            }
            if !is_element(&target) {
                continue;
            }
            let node = target.unchecked_into::<Element>();
            match attribute.as_deref() {
                Some("open" | "popover") => {
                    if attribute.as_deref() == Some("open") {
                        has_native_change = true;
                        if matches(&node, ":modal") {
                            self.mark_modal(&node);
                        }
                    }
                    should_schedule |= node.local_name() == "dialog";
                }
                Some("data-open" | "data-scrim" | "data-height" | "data-snap-points") => {
                    if attribute.as_deref() == Some("data-open")
                        && node.has_attribute("data-astryx-sheet")
                    {
                        let mut batches = self.state_batches.borrow_mut();
                        if let Some((_, old)) = batches.iter_mut().find(|(host, _)| *host == node) {
                            *old = batch;
                        } else {
                            batches.push((node.clone(), batch));
                        }
                    }
                    if matches!(
                        attribute.as_deref(),
                        Some("data-height" | "data-snap-points")
                    ) && let Some(sheet) = members.iter().find(|sheet| sheet.root == node)
                    {
                        sheet.measure();
                    }
                    should_schedule |= node.local_name() == "dialog";
                }
                _ => {
                    should_schedule |= members
                        .iter()
                        .any(|sheet| contains(&node, Some(&sheet.root)))
                }
            }
        }
        if has_native_change {
            self.refresh_modals();
        }
        if should_schedule {
            self.schedule();
        }
    }
}

impl Drop for Stack {
    fn drop(&mut self) {
        self.stop();
    }
}

struct Bindings {
    observer: MutationObserver,
    _observe: Closure<dyn Fn(Array)>,
    listeners: Vec<InputSubscription>,
}

impl Bindings {
    fn attach(stack: &Rc<Stack>) -> Result<Self, JsValue> {
        let owner = Rc::downgrade(stack);
        let callback = Closure::own_aborting(move |records: Array| {
            if let Some(stack) = owner.upgrade() {
                stack.mutations(records);
            }
        });
        let constructor: Function = property(stack.view.as_ref(), "MutationObserver").dyn_into()?;
        let observer: MutationObserver =
            Reflect::construct(&constructor, &Array::of1(callback.as_ref()))?.unchecked_into();
        let mut bindings = Self {
            observer,
            _observe: callback,
            listeners: Vec::new(),
        };
        let options = Object::new();
        for key in ["attributes", "childList", "subtree"] {
            set_property(&options, key, &JsValue::TRUE)?;
        }
        let attributes = ATTRIBUTES
            .iter()
            .map(|attr| JsValue::from_str(attr))
            .collect::<Array>();
        set_property(&options, "attributeFilter", attributes.as_ref())?;
        bindings.observer.observe(&stack.document, &options)?;
        let capture = InputListenerOptions {
            is_capture: true,
            ..InputListenerOptions::default()
        };
        for name in ["toggle", "pointerdown", "click", "keydown"] {
            let owner = Rc::downgrade(stack);
            bindings.listeners.push(listen_input(
                &stack.document,
                name,
                move |event| {
                    if let Some(stack) = owner.upgrade() {
                        match name {
                            "toggle" => stack.schedule(),
                            "keydown" => {
                                stack.last_press.take();
                            }
                            _ => {
                                stack
                                    .last_press
                                    .replace(event_element(&event).map(|target| Press {
                                        target,
                                        time: stack.now(),
                                    }));
                            }
                        }
                    }
                    Ok(())
                },
                capture,
            )?);
        }
        let owner = Rc::downgrade(stack);
        bindings.listeners.push(listen_input(
            &stack.view,
            "resize",
            move |_| {
                if let Some(stack) = owner.upgrade() {
                    stack.schedule();
                }
                Ok(())
            },
            InputListenerOptions::default(),
        )?);
        Ok(bindings)
    }
}

impl Drop for Bindings {
    fn drop(&mut self) {
        self.observer.disconnect();
    }
}

fn requested_mode(sheet: &Sheet) -> Presentation {
    if sheet.attr_is("data-scrim", "true") {
        Presentation::Modal
    } else {
        Presentation::Nonmodal
    }
}

fn same(left: &Sheet, right: &Sheet) -> bool {
    std::ptr::eq(left, right)
}

fn includes(stack: &[Rc<Sheet>], sheet: &Sheet) -> bool {
    stack.iter().any(|member| same(member, sheet))
}

fn can_retain(sheet: &Sheet) -> bool {
    sheet.is_attached() && !sheet.attr_is("data-switcher", "true") && sheet.root.is_connected()
}

fn toggle(node: &Element, name: &str, enabled: bool) {
    if enabled != node.has_attribute(name) {
        if enabled {
            let _ = node.set_attribute(name, "");
        } else {
            let _ = node.remove_attribute(name);
        }
    }
}

fn clear_depth(sheet: &Sheet) {
    toggle(&sheet.root, DEPTH, false);
    toggle(&sheet.root, DIMMER, false);
}

fn tree_order(a: &Element, b: &Element) -> Ordering {
    let position = a.compare_document_position(b);
    if position & Node::DOCUMENT_POSITION_FOLLOWING != 0 {
        Ordering::Less
    } else if position & Node::DOCUMENT_POSITION_PRECEDING != 0 {
        Ordering::Greater
    } else {
        Ordering::Equal
    }
}

fn restore_final(sheet: &Sheet) {
    let reference = sheet
        .flow_ref
        .borrow()
        .clone()
        .or_else(|| sheet.root.get_attribute("data-final-focus"));
    let opener = sheet.opener.borrow().clone();
    let target = reference
        .filter(|id| !id.is_empty())
        .and_then(|id| sheet.doc.get_element_by_id(&id))
        .or_else(|| opener.clone());
    focus(target.as_ref());
    if sheet
        .doc
        .active_element()
        .as_ref()
        .is_some_and(|active| sheet.is_document_body(active))
        && sheet.doc.active_element() != target
    {
        focus(opener.as_ref());
    }
}

fn prepare_opening(sheet: &Sheet, previous: Option<&Sheet>, opener: Option<&Element>) {
    if previous.is_none() && sheet.panel.is_drag_exiting() {
        return;
    }
    sheet.opener.replace(previous.map_or_else(
        || opener.cloned(),
        |previous| previous.opener.borrow().clone(),
    ));
    sheet.flow_ref.replace(previous.map(|previous| {
        previous
            .flow_ref
            .borrow()
            .clone()
            .or_else(|| previous.root.get_attribute("data-final-focus"))
            .unwrap_or_default()
    }));
}
