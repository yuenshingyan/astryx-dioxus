use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::JsCast;
use web_sys::{Document, Element, Event, KeyboardEvent};

use super::super::ListFocusOrientation;
use super::navigation::{Navigation, Step, style_property};
use super::platform::{Observation, focus_target, has_client_rects};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

const BOUNDARY: &str = "[role=toolbar], [popover], [role=tablist], [role=radiogroup], [role=menu], [data-astryx-tab-list-owner]";
const EDITORS: &str = "textarea,input:not([type=button]):not([type=submit]):not([type=reset]),[contenteditable]:not([contenteditable=false])";
const OBSERVED: &[&str] = &[
    "disabled",
    "aria-disabled",
    "hidden",
    "inert",
    "style",
    "class",
];
const TAB_OBSERVED: &[&str] = &[
    "disabled",
    "aria-disabled",
    "hidden",
    "inert",
    "style",
    "class",
    "aria-selected",
    "aria-current",
    "tabindex",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CompositeListKind {
    Toolbar,
    Tabs,
}

impl CompositeListKind {
    fn selector(self) -> &'static str {
        match self {
            Self::Toolbar => "button,input,a[href],[tabindex]",
            Self::Tabs => ".astryx-tab[data-tab-value]",
        }
    }

    fn orientation(self, root: &Element) -> ListFocusOrientation {
        if root.get_attribute("aria-orientation").as_deref() == Some("vertical") {
            ListFocusOrientation::Vertical
        } else if self == Self::Tabs && root.get_attribute("role").as_deref() != Some("tablist") {
            ListFocusOrientation::Both
        } else {
            ListFocusOrientation::Horizontal
        }
    }
}

/// The native document listener and roving state for an already mounted composite.
/// This policy is separate from the opt-in caret guard on the public ListFocus hook.
pub(crate) struct CompositeListFocus {
    _listeners: [InputSubscription; 2],
    _state: Rc<CompositeState>,
}

impl CompositeListFocus {
    pub(crate) fn attach(root: &Element, kind: CompositeListKind) -> Option<Self> {
        let document = root.owner_document()?;
        let state = Rc::new(CompositeState {
            root: root.clone(),
            kind,
            roving: RefCell::new(Roving::default()),
            observation: RefCell::new(None),
        });
        let focus = Rc::downgrade(&state);
        let on_focus = listen_input(
            root.as_ref(),
            "focusin",
            move |event| {
                if let Some(state) = focus.upgrade()
                    && let Some(target) = event_target(&event)
                    && state.owns(&target)
                    && state.items().contains(&target)
                {
                    state.sync(Some(&target));
                }
                Ok(())
            },
            InputListenerOptions::default(),
        )
        .ok()?;
        let keyboard = Rc::downgrade(&state);
        let on_key = listen_input(
            document.as_ref(),
            "keydown",
            move |event| {
                if let Some(state) = keyboard.upgrade()
                    && let Some(event) = event.dyn_ref::<KeyboardEvent>()
                {
                    state.keydown(event);
                }
                Ok(())
            },
            InputListenerOptions::default(),
        )
        .ok()?;
        let changed = Rc::downgrade(&state);
        let observed = match kind {
            CompositeListKind::Toolbar => OBSERVED,
            CompositeListKind::Tabs => TAB_OBSERVED,
        };
        *state.observation.borrow_mut() = Observation::observe(root, Some(observed), move || {
            if let Some(state) = changed.upgrade() {
                state.sync_active();
            }
        });
        state.sync_active();
        Some(Self {
            _listeners: [on_focus, on_key],
            _state: state,
        })
    }
}

#[derive(Default)]
struct Roving {
    saved: Vec<(Element, Option<String>)>,
    current: Option<Element>,
}

struct CompositeState {
    root: Element,
    kind: CompositeListKind,
    observation: RefCell<Option<Observation>>,
    roving: RefCell<Roving>,
}

impl CompositeState {
    fn owns(&self, target: &Element) -> bool {
        target.closest(BOUNDARY).ok().flatten().as_ref() == Some(&self.root)
    }

    fn items(&self) -> Vec<Element> {
        let Ok(nodes) = self.root.query_selector_all(self.kind.selector()) else {
            return Vec::new();
        };
        (0..nodes.length())
            .filter_map(|index| nodes.item(index))
            .map(JsCast::unchecked_into::<Element>)
            .filter(|item| {
                self.owns(item)
                    && !matches_selector(item, ":disabled")
                    && item
                        .closest("[hidden],[inert]")
                        .is_ok_and(|node| node.is_none())
                    && has_client_rects(item)
                    && style_property(item, "visibility").as_deref() == Some("visible")
            })
            .collect()
    }

    fn sync_active(&self) {
        let active = self
            .root
            .owner_document()
            .as_ref()
            .and_then(Document::active_element);
        self.sync(active.as_ref());
    }

    fn sync(&self, preferred: Option<&Element>) {
        let Ok(mut roving) = self.roving.try_borrow_mut() else {
            return;
        };
        let items = self.items();
        roving.saved.retain(|(item, value)| {
            if items.contains(item) {
                return true;
            }
            restore(item, value.as_deref());
            false
        });
        roving.current = preferred
            .filter(|item| items.contains(item))
            .or_else(|| {
                roving
                    .current
                    .as_ref()
                    .filter(|item| items.contains(item) && !is_disabled(item))
            })
            .or_else(|| {
                items.iter().find(|item| {
                    self.kind == CompositeListKind::Tabs
                        && matches_selector(item, "[aria-current=true], [aria-selected=true]")
                })
            })
            .or_else(|| items.iter().find(|item| !is_disabled(item)))
            .or_else(|| items.first())
            .cloned();
        for item in items {
            let original = item.get_attribute("tabindex");
            if !roving.saved.iter().any(|(saved, _)| saved == &item) {
                roving.saved.push((item.clone(), original.clone()));
            }
            let value = if roving.current.as_ref() == Some(&item) {
                "0"
            } else {
                "-1"
            };
            if original.as_deref() != Some(value) {
                let _ = item.set_attribute("tabindex", value);
            }
        }
    }

    fn keydown(&self, event: &KeyboardEvent) {
        if event.default_prevented()
            || event.is_composing()
            || event.shift_key()
            || event.ctrl_key()
            || event.alt_key()
            || event.meta_key()
        {
            return;
        }
        let Some(target) = event_target(event) else {
            return;
        };
        if !self.owns(&target)
            || matches_selector(&target, EDITORS)
            || (self.kind == CompositeListKind::Toolbar && matches_selector(&target, "select"))
        {
            return;
        }
        let orientation = self.kind.orientation(&self.root);
        let Some(navigation) =
            Navigation::for_key(&self.root, orientation, true, false, &event.key())
        else {
            return;
        };
        let items = self.items();
        if self.kind == CompositeListKind::Tabs && !items.contains(&target) {
            return;
        }
        let enabled: Vec<_> = items.iter().filter(|item| !is_disabled(item)).collect();
        let Some(last) = enabled.len().checked_sub(1) else {
            return;
        };
        let current = enabled.iter().position(|&item| item == &target);
        let index = match navigation {
            Navigation::Edge(Step::Forward) => 0,
            Navigation::Edge(Step::Backward) => last,
            Navigation::Adjacent(Step::Forward) => current
                .filter(|&index| index < last)
                .map_or(0, |index| index + 1),
            Navigation::Adjacent(Step::Backward) => current
                .and_then(|index| index.checked_sub(1))
                .unwrap_or(last),
            Navigation::Page(_) => return,
        };
        event.prevent_default();
        focus_target(enabled[index]);
    }
}

impl Drop for CompositeState {
    fn drop(&mut self) {
        self.observation.get_mut().take();
        for (item, original) in &self.roving.get_mut().saved {
            restore(item, original.as_deref());
        }
    }
}

fn restore(item: &Element, original: Option<&str>) {
    if let Some(original) = original {
        let _ = item.set_attribute("tabindex", original);
    } else {
        let _ = item.remove_attribute("tabindex");
    }
}

fn is_disabled(item: &Element) -> bool {
    matches_selector(item, "[aria-disabled=true]")
}

fn matches_selector(element: &Element, selector: &str) -> bool {
    element.matches(selector).unwrap_or(false)
}

fn event_target(event: &Event) -> Option<Element> {
    event.target()?.dyn_into().ok()
}
