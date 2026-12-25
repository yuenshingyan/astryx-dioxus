// Native boundary for the connected-surface controller owned by ButtonGroup.

mod geometry;
mod platform;
mod runtime;

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::{EventHandler, MountedEvent, use_drop, use_hook};
use wasm_bindgen::JsCast;
use web_sys::{Element, Event, KeyboardEvent, MediaQueryList, Window};

use crate::utils::node_type::is_element;
use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};

use self::geometry::{HitArea, update_positions};
use self::platform::{
    MutationObservation, closest, has_attribute, is_visible, matches, select, stamp,
};
use self::runtime::GroupRuntime;

const BOUNDARY: &str = "[role=\"group\"],[popover],dialog";
const BUTTON: &str = ".astryx-button";
const TAB_INDEX: &str = "tabindex";
const TOUCH_ACTION: &str = "data-astryx-touch-action";
const POSITION: &str = "data-astryx-group-position";
const ORIENTATION: &str = "data-astryx-group-orientation";
const TRACK: &str = "data-astryx-group-track";

pub(super) fn use_controller() -> EventHandler<MountedEvent> {
    let controller = use_hook(|| Rc::new(RefCell::new(None::<GroupRegistration>)));
    let cleanup = controller.clone();
    use_drop(move || {
        let previous = cleanup.borrow_mut().take();
        drop(previous);
    });
    EventHandler::new(move |event: MountedEvent| {
        let previous = controller.borrow_mut().take();
        drop(previous);
        let next = event
            .data()
            .downcast::<Element>()
            .cloned()
            .and_then(GroupRegistration::attach);
        drop(controller.replace(next));
    })
}

struct GroupRegistration {
    record: Rc<GroupRecord>,
    runtime: GroupRuntime,
    mutations: Option<MutationObservation>,
    neighbours: Option<MutationObservation>,
}

impl GroupRegistration {
    fn attach(root: Element) -> Option<Self> {
        let doc = root.owner_document()?;
        let view = doc.default_view()?;
        let runtime = GroupRuntime::for_document(doc, &view)?;
        let record = GroupRecord::new(root, view, runtime.coarse.clone());
        runtime.register(&record);
        let neighbours = record.root.parent_element().and_then(|parent| {
            let record = Rc::downgrade(&record);
            MutationObservation::new(
                &parent,
                &["style", "class", "hidden", "disabled"],
                move || {
                    if let Some(record) = record.upgrade() {
                        record.repair();
                    }
                },
            )
        });
        record.repair();
        let mutations = MutationObservation::new(
            &record.root,
            &[
                "disabled",
                "aria-disabled",
                "aria-busy",
                "hidden",
                "style",
                "class",
                "tabindex",
                "role",
                "popover",
                "data-orientation",
            ],
            {
                let record = Rc::downgrade(&record);
                move || {
                    if let Some(record) = record.upgrade() {
                        record.repair();
                    }
                }
            },
        );
        Some(Self {
            record,
            runtime,
            mutations,
            neighbours,
        })
    }
}

impl Drop for GroupRegistration {
    fn drop(&mut self) {
        drop(self.mutations.take());
        drop(self.neighbours.take());
        self.runtime.unregister(&self.record.root);
        self.record.dispose();
    }
}

#[derive(Default)]
struct Members {
    originals: Vec<(Element, Option<String>)>,
    stop: Option<Element>,
    stop_key: Option<String>,
}

struct GroupRecord {
    root: Element,
    view: Window,
    coarse: Option<MediaQueryList>,
    resize: Option<ResizeObservation>,
    state: RefCell<Members>,
}

impl GroupRecord {
    fn new(root: Element, view: Window, coarse: Option<MediaQueryList>) -> Rc<Self> {
        Rc::<Self>::new_cyclic(|record| {
            let weak = record.clone();
            let resize = ResizeObservation::new(&view, move |_| {
                if let Some(record) = weak.upgrade() {
                    record.repair();
                }
            });
            if let Some(resize) = &resize {
                resize.observe(&root, ResizeBox::Content);
                if let Some(parent) = root.parent_element() {
                    resize.observe(&parent, ResizeBox::Content);
                }
            }
            Self {
                root,
                view,
                coarse,
                resize,
                state: RefCell::new(Members::default()),
            }
        })
    }

    fn members(&self) -> Vec<Element> {
        select(self.root.query_selector_all("button,a[href],[tabindex]"))
            .filter(|element| {
                owner(element).as_ref() == Some(&self.root)
                    && is_visible(&self.view, element)
                    && !matches(element, ":disabled")
            })
            .collect()
    }

    fn repair(&self) {
        let list = self.members();
        let tracks =
            self.coarse.as_ref().is_some_and(MediaQueryList::matches) && is_enabled(&self.root);
        let orientation = self.root.get_attribute("data-orientation");
        let is_vertical = orientation.as_deref() == Some("vertical");
        stamp(
            &self.root,
            TOUCH_ACTION,
            tracks.then_some(if is_vertical { "pan-x" } else { "pan-y" }),
        );
        let mut state = self.state.borrow_mut();
        state.originals.retain(|(element, previous)| {
            if list.contains(element) {
                return true;
            }
            restore(element, previous.as_deref());
            if let Some(resize) = &self.resize {
                resize.unobserve(element);
            }
            false
        });
        for element in &list {
            if !state.originals.iter().any(|(saved, _)| saved == element) {
                state
                    .originals
                    .push((element.clone(), element.get_attribute(TAB_INDEX)));
                if let Some(resize) = &self.resize {
                    resize.observe(element, ResizeBox::Content);
                }
            }
        }
        let active = self
            .root
            .owner_document()
            .and_then(|doc| doc.active_element());
        // Keep a disabled/busy holder discoverable. If it was replaced (e.g.
        // an anchor became a disabled button), reuse its stable identity.
        let stop = active
            .as_ref()
            .filter(|element| list.contains(element))
            .or_else(|| state.stop.as_ref().filter(|element| list.contains(element)))
            .or_else(|| {
                let key = state.stop_key.as_ref()?;
                list.iter()
                    .find(|element| key_of(element).as_ref() == Some(key))
            })
            .or_else(|| list.iter().find(|element| is_enabled(element)))
            .or_else(|| list.first());
        let stop = stop.cloned();
        set_stop(&mut state, &list, stop.as_ref());
        drop(state);

        HitArea::update(&self.root, &self.view, &list, tracks);
        update_positions(&self.root, &self.view, &list, orientation.as_deref());
    }

    fn navigate(&self, target: &Element, event: &KeyboardEvent) {
        let (next, previous) = if has_attribute(&self.root, "data-orientation", "vertical") {
            ("ArrowDown", "ArrowUp")
        } else if self
            .view
            .get_computed_style(&self.root)
            .ok()
            .flatten()
            .is_some_and(|style| {
                style
                    .get_property_value("direction")
                    .is_ok_and(|direction| direction == "rtl")
            })
        {
            ("ArrowLeft", "ArrowRight")
        } else {
            ("ArrowRight", "ArrowLeft")
        };
        let key = event.key();
        let key = key.as_str();
        if ![next, previous, "Home", "End"].contains(&key) {
            return;
        }
        let list = self.members();
        let Some(index) = list.iter().position(|element| element == target) else {
            return;
        };
        event.prevent_default();
        let destination = match key {
            "Home" => list.iter().find(|element| is_enabled(element)),
            "End" => list.iter().rfind(|element| is_enabled(element)),
            _ => wrapped_destination(&list, index, key == next, is_enabled),
        };
        if let Some(destination) = destination {
            set_stop(&mut self.state.borrow_mut(), &list, Some(destination));
            // Focus synchronously dispatches focusin and can re-enter repair.
            platform::focus(destination);
        }
    }

    fn dispose(&self) {
        if let Some(resize) = &self.resize {
            resize.disconnect();
        }
        for (element, previous) in self.state.take().originals {
            restore(&element, previous.as_deref());
        }
        HitArea::clear(&self.root);
        stamp(&self.root, TOUCH_ACTION, None);
    }
}

fn wrapped_destination<T>(
    list: &[T],
    index: usize,
    is_forward: bool,
    is_enabled: impl Fn(&T) -> bool,
) -> Option<&T> {
    let len = list.len();
    (1..=len)
        .map(|step| {
            if is_forward {
                (index + step) % len
            } else {
                (index + len - step) % len
            }
        })
        .map(|index| &list[index])
        .find(|item| is_enabled(item))
}

fn set_stop(state: &mut Members, list: &[Element], stop: Option<&Element>) {
    for element in list {
        stamp(
            element,
            TAB_INDEX,
            Some(if Some(element) == stop { "0" } else { "-1" }),
        );
    }
    state.stop_key = stop.and_then(key_of);
    state.stop = stop.cloned();
}

fn restore(element: &Element, tab_index: Option<&str>) {
    stamp(element, TAB_INDEX, tab_index);
    for name in [POSITION, ORIENTATION, TRACK] {
        stamp(element, name, None);
    }
}

fn owner(element: &Element) -> Option<Element> {
    closest(element, BOUNDARY)
}

fn is_enabled(element: &Element) -> bool {
    !has_attribute(element, "aria-disabled", "true")
}

fn key_of(element: &Element) -> Option<String> {
    element
        .get_attribute("data-astryx-button-id")
        .filter(|key| !key.is_empty())
        .or_else(|| element.get_attribute("id").filter(|key| !key.is_empty()))
}

fn event_element(event: &Event) -> Option<Element> {
    let target = event.target()?;
    is_element(target.as_ref()).then(|| target.unchecked_into())
}

#[cfg(test)]
mod tests {
    use super::wrapped_destination;

    #[test]
    fn arrows_wrap_and_skip_disabled_members_in_both_directions() {
        let members = [false, true, false, true];
        let indices = [0, 1, 2, 3];
        let enabled = |index: &usize| members[*index];
        assert_eq!(wrapped_destination(&indices, 3, true, enabled), Some(&1));
        assert_eq!(wrapped_destination(&indices, 1, false, enabled), Some(&3));
        assert_eq!(wrapped_destination(&indices, 0, false, enabled), Some(&3));
        assert_eq!(wrapped_destination(&indices, 0, true, |_| false), None);
    }
}
