use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Reflect, Set};
use web_sys::{Element, Window};

use super::TableStickyColumns;
use crate::table::browser::{MutationObservation, collection, element_property, query, style};
use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation, ResizeObserverEntry};

const PIN: &str = "data-astryx-table-pin";
const SEAM: &str = "data-astryx-table-pin-seam";
const INSET: &str = "--_table-sticky-inset";
const FADE: &str = "--_table-sticky-fade";
const KEY: &str = "data-column-key";

pub(super) fn use_mount(
    viewport_id: String,
    plugin: Option<TableStickyColumns>,
) -> EventHandler<MountedEvent> {
    let mut mounted = use_signal(|| None::<Element>);
    let slot = use_hook(|| Rc::new(RefCell::new(None::<Rc<Controller>>)));
    use_effect({
        let slot = Rc::clone(&slot);
        use_reactive((&plugin, &viewport_id), move |(plugin, id)| {
            let Some(viewport) = mounted() else { return };
            let mut slot = slot.borrow_mut();
            let Some(TableStickyColumns(config)) = plugin
                .filter(|plugin| !plugin.0.start_keys.is_empty() || !plugin.0.end_keys.is_empty())
            else {
                drop(slot.take());
                return;
            };
            if slot.as_ref().is_some_and(|controller| {
                controller.viewport != viewport || !controller.table.is_connected()
            }) {
                drop(slot.take());
            }
            if slot.is_none()
                && viewport
                    .get_attribute("data-astryx-scroll-viewport")
                    .as_deref()
                    == Some(id.as_str())
            {
                *slot = Controller::attach(viewport);
            }
            if let Some(controller) = slot.as_ref() {
                *controller.keys.borrow_mut() = (
                    config.start_keys.into_iter().collect(),
                    config.end_keys.into_iter().collect(),
                );
                controller.schedule();
            }
        })
    });
    use_drop(move || drop(slot.borrow_mut().take()));
    EventHandler::new(move |event: MountedEvent| {
        mounted.set(event.data().downcast::<Element>().cloned());
    })
}

#[derive(Clone, Copy)]
struct BorderBox {
    inline: f64,
    block: f64,
}

struct Anchor {
    cell: Element,
    size: Option<BorderBox>,
}

struct Controller {
    table: Element,
    viewport: Element,
    view: Window,
    keys: RefCell<(HashSet<String>, HashSet<String>)>,
    frame: Cell<Option<i32>>,
    on_frame: Closure<dyn Fn()>,
    resize: Option<ResizeObservation>,
    mutations: Option<MutationObservation>,
    anchors: RefCell<Vec<Anchor>>,
    pinned: RefCell<Set>,
}

impl Controller {
    fn attach(viewport: Element) -> Option<Rc<Self>> {
        let table = query(&viewport, ":scope > [data-scroll-content] > table")?;
        let view = table.owner_document()?.default_view()?;
        let controller = Rc::new_cyclic(|weak: &Weak<Self>| {
            let frame_owner = weak.clone();
            let on_frame = Closure::own_aborting(move || {
                if let Some(owner) = frame_owner.upgrade() {
                    owner.frame.set(None);
                    owner.sync();
                }
            });
            let resize_owner = weak.clone();
            let resize = ResizeObservation::new(&view, move |entries| {
                if let Some(owner) = resize_owner.upgrade() {
                    owner.measure(entries);
                    owner.schedule();
                }
            });
            let mutation_owner = weak.clone();
            let mutations = MutationObservation::new(&view, move |_| {
                if let Some(owner) = mutation_owner.upgrade() {
                    owner.schedule();
                }
            });
            Self {
                table,
                viewport,
                view,
                keys: RefCell::default(),
                frame: Cell::default(),
                on_frame,
                resize,
                mutations,
                anchors: RefCell::default(),
                pinned: RefCell::new(Set::new(&JsValue::UNDEFINED)),
            }
        });
        if let Some(resize) = &controller.resize {
            resize.observe(&controller.table, ResizeBox::Content);
            resize.observe(&controller.viewport, ResizeBox::Content);
        }
        if let Some(mutations) = &controller.mutations {
            mutations.observe(
                &controller.table,
                &["attributes", "childList", "subtree"],
                &[KEY, "colspan", "rowspan", "class", "dir", "style"],
            );
            let mut ancestor = controller.table.parent_element();
            while let Some(element) = ancestor {
                mutations.observe(&element, &["attributes"], &["class", "dir", "style"]);
                ancestor = element.parent_element();
            }
        }
        Some(controller)
    }

    fn schedule(&self) {
        if self.frame.get().is_none() {
            self.frame.set(
                self.view
                    .request_animation_frame(self.on_frame.as_ref().unchecked_ref())
                    .ok(),
            );
        }
    }

    fn measure(&self, entries: Array) {
        let mut anchors = self.anchors.borrow_mut();
        for entry in entries.iter() {
            let target = entry.unchecked_ref::<ResizeObserverEntry>().target();
            let Some(anchor) = anchors.iter_mut().find(|anchor| anchor.cell == target) else {
                continue;
            };
            let Ok(boxes) = Reflect::get(&entry, &"borderBoxSize".into()) else {
                continue;
            };
            if boxes.is_null_or_undefined() {
                continue;
            }
            let first = Reflect::get(&boxes, &JsValue::from(0)).unwrap_or(JsValue::UNDEFINED);
            let size = if first.is_null_or_undefined() {
                boxes
            } else {
                first
            };
            let dimension = |name: &str| {
                Reflect::get(&size, &name.into())
                    .ok()?
                    .as_f64()
                    .filter(|value| value.is_finite())
            };
            if let (Some(inline), Some(block)) = (dimension("inlineSize"), dimension("blockSize")) {
                anchor.size = Some(BorderBox { inline, block });
            }
        }
    }

    fn sync(&self) {
        let columns = element_property(&self.table, "tHead")
            .and_then(|head| {
                collection(&head, "rows")
                    .into_iter()
                    .rev()
                    .map(|row| collection(&row, "cells"))
                    .find(|cells| {
                        single_track(cells) && cells.iter().any(|cell| cell.has_attribute(KEY))
                    })
            })
            .unwrap_or_default();
        let mut anchors = self.anchors.borrow_mut();
        if let Some(resize) = &self.resize {
            for anchor in anchors
                .iter()
                .filter(|anchor| !columns.contains(&anchor.cell))
            {
                resize.unobserve(&anchor.cell);
            }
        }
        *anchors = columns
            .iter()
            .map(|cell| {
                if let Some(anchor) = anchors.iter().find(|anchor| anchor.cell == *cell) {
                    return Anchor {
                        cell: cell.clone(),
                        size: anchor.size,
                    };
                }
                if let Some(resize) = &self.resize {
                    resize.observe(cell, ResizeBox::Border);
                }
                Anchor {
                    cell: cell.clone(),
                    size: None,
                }
            })
            .collect();
        let (start, end) = &*self.keys.borrow();
        let keys: Vec<_> = columns.iter().map(|cell| cell.get_attribute(KEY)).collect();
        let start_count = keys
            .iter()
            .rposition(|key| key.as_ref().is_some_and(|key| start.contains(key)))
            .map_or(0, |last| last + 1);
        let end_start = keys
            .iter()
            .position(|key| key.as_ref().is_some_and(|key| end.contains(key)))
            .map_or(columns.len(), |first| first.max(start_count));
        let next = Set::new(&JsValue::UNDEFINED);
        if start_count > 0 || end_start < columns.len() {
            let computed = self.view.get_computed_style(&self.table).ok().flatten();
            let property = |name| {
                computed
                    .as_ref()
                    .and_then(|style| style.get_property_value(name).ok())
                    .unwrap_or_default()
            };
            let mode = property("writing-mode");
            let is_vertical = vertical(&mode);
            let is_reversed = (property("direction") == "rtl") != (mode == "sideways-lr");
            let (toward_start, toward_end) = match (is_vertical, is_reversed) {
                (true, true) => ("bottom", "top"),
                (true, false) => ("top", "bottom"),
                (false, true) => ("right", "left"),
                (false, false) => ("left", "right"),
            };
            // Resize entries are CSS pixels before ancestor transforms. Wait for every new anchor.
            let Some(widths) = anchors
                .iter()
                .map(|anchor| {
                    let size = anchor.size?;
                    let cell_mode = self
                        .view
                        .get_computed_style(&anchor.cell)
                        .ok()
                        .flatten()
                        .and_then(|style| style.get_property_value("writing-mode").ok())
                        .unwrap_or_default();
                    Some(if is_vertical == vertical(&cell_mode) {
                        size.inline
                    } else {
                        size.block
                    })
                })
                .collect::<Option<Vec<_>>>()
            else {
                return;
            };
            let has_middle = start_count < end_start;
            let mut placements = vec![None; columns.len()];
            let mut offset = 0.0;
            for i in 0..start_count {
                placements[i] = Some((
                    "start",
                    offset,
                    (has_middle && i + 1 == start_count).then_some(toward_end),
                ));
                offset += widths[i];
            }
            offset = 0.0;
            for i in (end_start..columns.len()).rev() {
                placements[i] = Some((
                    "end",
                    offset,
                    (has_middle && i == end_start).then_some(toward_start),
                ));
                offset += widths[i];
            }
            for row in collection(&self.table, "rows") {
                let cells = collection(&row, "cells");
                if cells.len() != columns.len() || !single_track(&cells) {
                    continue;
                }
                for (cell, placement) in cells.into_iter().zip(&placements) {
                    if let Some((edge, inset, fade)) = placement {
                        attribute(&cell, PIN, Some(edge));
                        attribute(&cell, SEAM, fade.map(|_| ""));
                        property_style(&cell, INSET, Some(&format!("{inset}px")));
                        property_style(&cell, FADE, *fade);
                        next.add(cell.as_ref());
                    }
                }
            }
        }
        let mut pinned = self.pinned.borrow_mut();
        for prior in Array::from(pinned.as_ref())
            .iter()
            .filter(|prior| !next.has(prior))
        {
            clear(prior.unchecked_ref());
        }
        *pinned = next;
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        if let Some(frame) = self.frame.take() {
            let _ = self.view.cancel_animation_frame(frame);
        }
        drop(self.resize.take());
        drop(self.mutations.take());
        for cell in Array::from(self.pinned.get_mut().as_ref()).iter() {
            clear(cell.unchecked_ref());
        }
    }
}

fn vertical(mode: &str) -> bool {
    mode.starts_with("vertical") || mode.starts_with("sideways")
}

fn single_track(cells: &[Element]) -> bool {
    cells.iter().all(|cell| {
        ["colSpan", "rowSpan"].iter().all(|name| {
            Reflect::get(cell.as_ref(), &(*name).into())
                .ok()
                .and_then(|value| value.as_f64())
                == Some(1.0)
        })
    })
}

fn attribute(cell: &Element, name: &str, value: Option<&str>) {
    if cell.get_attribute(name).as_deref() != value {
        if let Some(value) = value {
            let _ = cell.set_attribute(name, value);
        } else {
            let _ = cell.remove_attribute(name);
        }
    }
}

fn property_style(cell: &Element, name: &str, value: Option<&str>) {
    let style = style(cell);
    if style.get_property_value(name).unwrap_or_default() != value.unwrap_or_default() {
        if let Some(value) = value {
            let _ = style.set_property(name, value);
        } else {
            let _ = style.remove_property(name);
        }
    }
}

fn clear(cell: &Element) {
    attribute(cell, PIN, None);
    attribute(cell, SEAM, None);
    property_style(cell, INSET, None);
    property_style(cell, FADE, None);
}
