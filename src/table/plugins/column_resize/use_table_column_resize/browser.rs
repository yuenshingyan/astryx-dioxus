use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, Event, KeyboardEvent, Node, PointerEvent, Window};

use super::{TableColumnResize, TableResizeWidths};
use crate::table::browser::{
    Listener, MutationObservation, MutationRecord, collection, element_property, query, rect_width,
    style,
};
use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};

const WIDTH: &str = "--_table-resize-column-width";
const TOTAL: &str = "--_table-resize-table-width";
const HANDLE: &str = ".astryx-table-resize-handle";
const COLUMN: &str = "data-astryx-resize-column";

pub(super) fn use_mount(
    viewport_id: String,
    plugin: TableColumnResize,
) -> EventHandler<MountedEvent> {
    let on_commit = use_callback(move |widths| {
        if let Some(callback) = plugin.0.on_column_resize_end {
            callback.call(widths);
        }
    });
    let slot = use_hook(|| Rc::new(RefCell::new(None::<Controller>)));
    use_drop({
        let slot = Rc::clone(&slot);
        move || drop(slot.borrow_mut().take())
    });
    EventHandler::new(move |event: MountedEvent| {
        drop(slot.borrow_mut().take());
        if let Some(mounted) = event.data().downcast::<Element>() {
            *slot.borrow_mut() = Controller::attach(mounted, &viewport_id, on_commit);
        }
    })
}

struct Controller {
    state: Rc<RefCell<State>>,
    _resize: Option<ResizeObservation>,
    _mutations: Option<MutationObservation>,
    listeners: Vec<Listener>,
}

impl Controller {
    fn attach(
        mounted: &Element,
        viewport_id: &str,
        on_commit: Callback<TableResizeWidths>,
    ) -> Option<Self> {
        let content = mounted
            .parent_element()
            .filter(|parent| parent.has_attribute("data-scroll-content"))?;
        let viewport = content.parent_element()?;
        if viewport
            .get_attribute("data-astryx-scroll-viewport")
            .as_deref()
            != Some(viewport_id)
        {
            return None;
        }
        let table = query(&content, ":scope > table[data-column-resize]")?;
        let view = table.owner_document()?.default_view()?;
        let state = Rc::new(RefCell::new(State {
            table: table.clone(),
            content: content.clone(),
            view: view.clone(),
            columns: Vec::new(),
            layout_width: 0,
            session: None,
        }));
        let mut listeners = Vec::new();
        for name in [
            "pointerdown",
            "pointermove",
            "pointerup",
            "pointercancel",
            "lostpointercapture",
            "keydown",
            "focusout",
            "click",
        ] {
            let state = Rc::downgrade(&state);
            listeners.push(Listener::new(table.as_ref(), name, move |event| {
                if let Some(state) = state.upgrade() {
                    let changes = state.borrow_mut().event(name, &event);
                    if let Some(changes) = changes {
                        on_commit.call(changes);
                    }
                }
            })?);
        }
        let weak = Rc::downgrade(&state);
        listeners.push(Listener::new(view.as_ref(), "resize", move |_| {
            if let Some(state) = weak.upgrade() {
                state.borrow().update_accessibility();
            }
        })?);
        let weak = Rc::downgrade(&state);
        let resize = ResizeObservation::new(&view, move |_| {
            if let Some(state) = weak.upgrade() {
                let mut state = state.borrow_mut();
                if state.content.client_width() != state.layout_width && state.session.is_none() {
                    state.layout();
                } else {
                    state.update_accessibility();
                }
            }
        });
        if let Some(resize) = &resize {
            resize.observe(&content, ResizeBox::Content);
            resize.observe(&table, ResizeBox::Content);
        }
        let weak = Rc::downgrade(&state);
        let mutations = MutationObservation::new(&view, move |records| {
            let Some(state) = weak.upgrade() else { return };
            let mut state = state.borrow_mut();
            let head = element_property(&state.table, "tHead");
            let should_layout = records.iter().any(|record| {
                let record: MutationRecord = record.unchecked_into();
                let target = record.mutation_target();
                if target == *state.table.unchecked_ref::<Node>() {
                    return true;
                }
                let element = if target.node_type() == Node::ELEMENT_NODE {
                    Some(target.unchecked_into::<Element>())
                } else {
                    target.parent_element()
                };
                head.is_some()
                    && element.and_then(|element| element.closest("thead").ok().flatten()) == head
            });
            if should_layout {
                if state.session.is_some() {
                    state.finish(false);
                } else {
                    state.layout();
                }
            }
        });
        if let Some(mutations) = &mutations {
            mutations.observe(
                &table,
                &["childList", "subtree", "characterData", "attributes"],
                &[
                    COLUMN,
                    "data-column-key",
                    "data-resize-fixed",
                    "data-resize-min",
                    "data-resize-max",
                    "data-resize-weight",
                    "data-resize-floor",
                    "data-resize-enabled",
                    "data-resize-name-template",
                    "data-resize-value-template",
                ],
            );
        }
        state.borrow_mut().layout();
        Some(Self {
            state,
            _resize: resize,
            _mutations: mutations,
            listeners,
        })
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        self.listeners.clear();
        let mut state = self.state.borrow_mut();
        state.finish(false);
        for col in &state.columns {
            let _ = style(&col.cell).remove_property(WIDTH);
        }
        let _ = style(&state.table).remove_property(TOTAL);
    }
}

struct Column {
    key: String,
    fixed: Option<f64>,
    weight: f64,
    floor: f64,
    min: f64,
    max: f64,
    is_enabled: bool,
    handle: Option<Element>,
    cell: Element,
}

impl Column {
    fn read(cell: Element) -> Self {
        let number = |name| cell.get_attribute(name)?.parse().ok();
        Self {
            key: cell.get_attribute("data-column-key").unwrap_or_default(),
            fixed: number("data-resize-fixed"),
            weight: number("data-resize-weight").unwrap_or_default(),
            floor: number("data-resize-floor").unwrap_or_default(),
            min: number("data-resize-min").unwrap_or_default(),
            max: number("data-resize-max").unwrap_or(f64::INFINITY),
            is_enabled: cell.get_attribute("data-resize-enabled").as_deref() == Some("true"),
            handle: query(&cell, ":scope > .astryx-table-resize-handle"),
            cell,
        }
    }
}

struct Pointer {
    id: i32,
    start_x: i32,
}

struct Session {
    index: usize,
    neighbor: Option<usize>,
    initial: Vec<f64>,
    widths: Vec<f64>,
    pointer: Option<Pointer>,
    total: f64,
    direction: f64,
}

struct State {
    table: Element,
    content: Element,
    view: Window,
    columns: Vec<Column>,
    layout_width: i32,
    session: Option<Session>,
}

impl State {
    fn update_accessibility(&self) {
        let fallback_max = self
            .table
            .owner_document()
            .and_then(|doc| doc.document_element())
            .map_or(0.0, |root| f64::from(root.client_width()));
        for col in &self.columns {
            let Some(handle) = &col.handle else { continue };
            let width = rect_width(&col.cell).round();
            let max = if col.max.is_finite() {
                col.max
            } else {
                fallback_max
            };
            for (name, value) in [
                ("aria-valuenow", width),
                ("aria-valuemin", col.min.min(width)),
                ("aria-valuemax", width.max(col.min).max(max)),
            ] {
                let _ = handle.set_attribute(name, &value.to_string());
            }
            if col.max.is_finite() {
                let _ = handle.remove_attribute("aria-valuetext");
            } else if let Some(template) = handle.get_attribute("data-resize-value-template") {
                let _ = handle.set_attribute(
                    "aria-valuetext",
                    &template.replacen("{width}", &width.to_string(), 1),
                );
            }
            if let Some(template) = handle.get_attribute("data-resize-name-template") {
                let label = query(&col.cell, ":scope > [data-resize-label]")
                    .and_then(|node| node.text_content());
                let label = label
                    .as_deref()
                    .map(str::trim)
                    .filter(|label| !label.is_empty())
                    .unwrap_or(&col.key);
                let _ = handle.set_attribute("aria-label", &template.replacen("{label}", label, 1));
            }
        }
    }

    fn apply_widths(&self, widths: &[f64], total: f64) {
        for (col, width) in self.columns.iter().zip(widths) {
            let _ = style(&col.cell).set_property(WIDTH, &format!("{width}px"));
        }
        let _ = style(&self.table).set_property(TOTAL, &format!("{total}px"));
        self.update_accessibility();
    }

    fn layout(&mut self) {
        let rendered = element_property(&self.table, "tHead")
            .and_then(|head| collection(&head, "rows").into_iter().next())
            .map_or_else(Vec::new, |row| collection(&row, "cells"));
        for col in &self.columns {
            if !rendered.contains(&col.cell) || !col.cell.has_attribute(COLUMN) {
                let _ = style(&col.cell).remove_property(WIDTH);
            }
        }
        self.columns = rendered
            .iter()
            .filter(|cell| cell.has_attribute(COLUMN))
            .cloned()
            .map(Column::read)
            .collect();
        self.layout_width = self.content.client_width();
        if self.columns.is_empty() {
            let _ = style(&self.table).remove_property(TOTAL);
            return;
        }
        let unmanaged = rendered
            .iter()
            .filter(|cell| !cell.has_attribute(COLUMN))
            .map(rect_width)
            .sum::<f64>();
        let fixed = unmanaged + self.columns.iter().filter_map(|col| col.fixed).sum::<f64>();
        let flexible = self.columns.iter().filter(|col| col.fixed.is_none());
        let weight = flexible.clone().map(|col| col.weight).sum::<f64>();
        let remaining_unit = if weight == 0.0 {
            0.0
        } else {
            (f64::from(self.layout_width) - fixed) / weight
        };
        let unit = flexible.fold(remaining_unit, |unit, col| unit.max(col.floor / col.weight));
        let widths: Vec<_> = self
            .columns
            .iter()
            .map(|col| col.fixed.unwrap_or(col.weight * unit))
            .collect();
        self.apply_widths(&widths, widths.iter().sum::<f64>() + unmanaged);
    }

    fn target_index(&self, event: &Event) -> Option<usize> {
        let handle = event
            .target()?
            .dyn_into::<Element>()
            .ok()?
            .closest(HANDLE)
            .ok()??;
        self.columns
            .iter()
            .position(|col| col.handle.as_ref() == Some(&handle))
    }

    fn begin(&self, index: usize, pointer: Option<Pointer>) -> Option<Session> {
        let current = &self.columns[index];
        let neighbor = if current.weight != 0.0 {
            Some(
                self.columns
                    .iter()
                    .enumerate()
                    .skip(index + 1)
                    .find(|(_, col)| col.is_enabled)?
                    .0,
            )
        } else {
            self.columns
                .iter()
                .rposition(|col| col.is_enabled)
                .filter(|last| *last != index && self.columns[*last].weight != 0.0)
        };
        let initial: Vec<_> = self
            .columns
            .iter()
            .map(|col| col.fixed.unwrap_or_else(|| rect_width(&col.cell)))
            .collect();
        let is_rtl = self
            .view
            .get_computed_style(&current.cell)
            .ok()
            .flatten()
            .and_then(|style| style.get_property_value("direction").ok())
            .as_deref()
            == Some("rtl");
        Some(Session {
            index,
            neighbor,
            widths: initial.clone(),
            initial,
            pointer,
            total: rect_width(&self.table),
            direction: if is_rtl { -1.0 } else { 1.0 },
        })
    }

    fn preview(&mut self, delta: f64) {
        let Some(session) = &mut self.session else {
            return;
        };
        let col = &self.columns[session.index];
        let start = session.initial[session.index];
        // Keep zero reachable if a controlled width starts outside its interaction range.
        let mut min = (col.min - start).min(0.0);
        let mut max = (col.max - start).max(0.0);
        let adjacent = session.neighbor.map(|index| {
            let before = session.initial[index];
            let col = &self.columns[index];
            (
                index,
                before,
                (col.min - before).min(0.0),
                (col.max - before).max(0.0),
            )
        });
        if let Some((_, _, lower, upper)) = adjacent
            && col.weight != 0.0
        {
            min = min.max(-upper);
            max = max.min(-lower);
        }
        let applied = delta.max(min).min(max);
        session.widths[session.index] = start + applied;
        if let Some((index, before, lower, upper)) = adjacent {
            session.widths[index] = before + (-applied).max(lower).min(upper);
        }
        let change = session
            .widths
            .iter()
            .zip(&session.initial)
            .map(|(now, before)| now - before)
            .sum::<f64>();
        let total = session.total + change;
        if let Some(session) = &self.session {
            self.apply_widths(&session.widths, total);
        }
    }

    fn finish(&mut self, should_commit: bool) -> Option<TableResizeWidths> {
        let session = self.session.take()?;
        if let Some(handle) = &self.columns[session.index].handle {
            let _ = handle.remove_attribute("data-resizing");
            if let Some(pointer) = session.pointer
                && handle.has_pointer_capture(pointer.id)
            {
                let _ = handle.release_pointer_capture(pointer.id);
            }
        }
        let changes = should_commit.then(|| {
            self.columns
                .iter()
                .zip(session.widths)
                .zip(session.initial)
                .filter(|((_, width), initial)| (width - initial).abs() > 0.001)
                .map(|((col, width), _)| (col.key.clone(), width))
                .collect::<TableResizeWidths>()
        });
        self.layout();
        changes.filter(|changes| !changes.is_empty())
    }

    fn pointer_event(&mut self, name: &str, event: &PointerEvent) -> Option<TableResizeWidths> {
        if name == "pointerdown" {
            let index = self.target_index(event.as_ref())?;
            if event.button() != 0
                || !event.is_primary()
                || event.pointer_type() == "touch"
                || self.has_pointer()
            {
                return None;
            }
            event.prevent_default();
            event.stop_propagation();
            self.finish(false);
            let id = event.pointer_id();
            self.session = self.begin(
                index,
                Some(Pointer {
                    id,
                    start_x: event.client_x(),
                }),
            );
            if self.session.is_some()
                && let Some(handle) = &self.columns[index].handle
            {
                let _ = handle.set_pointer_capture(id);
                let _ = handle.set_attribute("data-resizing", "");
            }
            return None;
        }
        let session = self.session.as_ref()?;
        let pointer = session
            .pointer
            .as_ref()
            .filter(|pointer| pointer.id == event.pointer_id())?;
        if matches!(name, "pointermove" | "pointerup") {
            self.preview(
                (f64::from(event.client_x()) - f64::from(pointer.start_x)) * session.direction,
            );
        }
        if name != "pointermove" {
            return self.finish(name == "pointerup");
        }
        None
    }

    fn has_pointer(&self) -> bool {
        self.session
            .as_ref()
            .is_some_and(|session| session.pointer.is_some())
    }

    fn key_down(&mut self, event: &KeyboardEvent) -> Option<TableResizeWidths> {
        let index = self.target_index(event.as_ref())?;
        let key = event.key();
        if self.has_pointer()
            || event.alt_key()
            || event.ctrl_key()
            || event.meta_key()
            || !matches!(
                key.as_str(),
                "Enter" | "Escape" | "Home" | "End" | "ArrowLeft" | "ArrowRight"
            )
        {
            return None;
        }
        event.prevent_default();
        event.stop_propagation();
        if self
            .session
            .as_ref()
            .is_some_and(|session| session.index != index)
        {
            self.finish(false);
        }
        if matches!(key.as_str(), "Enter" | "Escape") {
            return self.finish(key == "Enter");
        }
        let col = &self.columns[index];
        if key == "End" && !col.max.is_finite() {
            return None;
        }
        if self.session.is_none() {
            self.session = self.begin(index, None);
        }
        let session = self.session.as_ref()?;
        let start = session.initial[index];
        let delta = match key.as_str() {
            "Home" => col.min - start,
            "End" => col.max - start,
            _ => {
                let sign = if key == "ArrowRight" { 1.0 } else { -1.0 };
                let step = if event.shift_key() { 50.0 } else { 10.0 };
                session.widths[index] - start + sign * session.direction * step
            }
        };
        self.preview(delta);
        None
    }

    fn event(&mut self, name: &str, event: &Event) -> Option<TableResizeWidths> {
        match name {
            "keydown" => self.key_down(event.dyn_ref()?),
            "focusout" => {
                if let Some(session) = &self.session
                    && session.pointer.is_none()
                    && self.target_index(event) == Some(session.index)
                {
                    self.finish(false);
                }
                None
            }
            "click" => {
                if self.target_index(event).is_some() {
                    event.stop_propagation();
                }
                None
            }
            _ => self.pointer_event(name, event.dyn_ref()?),
        }
    }
}
