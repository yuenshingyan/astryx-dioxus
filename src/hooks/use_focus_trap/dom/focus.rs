use std::iter::successors;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Reflect};
use web_sys::{Document, Element, Event, KeyboardEvent, Node, Window};

use crate::utils::flat_tree::{
    ShadowBoundary, deep_active_element, shadow_host_of, shadow_roots_outward,
};
use crate::utils::node_type::{is_dialog_shown, is_displayed_while_closed};

const FOCUSABLE: &str = "button, a[href], area[href], input:not([type=\"hidden\"]), select, textarea, \
    [tabindex], [contenteditable], audio[controls], video[controls], iframe, details > summary:first-child";
const EXCLUDED: &str = "[hidden], [inert], [aria-hidden=\"true\"]";

fn property(object: &JsValue, name: &str) -> Option<JsValue> {
    let value = Reflect::get(object, &JsValue::from_str(name)).ok()?;
    (!value.is_null_or_undefined()).then_some(value)
}

fn method(object: &JsValue, name: &str) -> Option<Function> {
    property(object, name)?.dyn_into().ok()
}

fn element(value: JsValue) -> Option<Element> {
    // A portal can mount into a different window's realm.
    (property(&value, "nodeType")?.as_f64()? == f64::from(Node::ELEMENT_NODE))
        .then(|| value.unchecked_into())
}

pub(super) fn keyboard_event(event: Event) -> Option<KeyboardEvent> {
    property(event.as_ref(), "key")?.as_string()?;
    Some(event.unchecked_into())
}

pub(super) fn matches(element: &Element, selector: &str) -> bool {
    element.matches(selector).unwrap_or(false)
}

fn shadow_host(scope: &Node) -> Option<Element> {
    shadow_host_of(scope)
}

fn open_shadow(host: &Element) -> Option<Node> {
    property(host.as_ref(), "shadowRoot").map(JsCast::unchecked_into)
}

fn parent(element: &Element) -> Option<Element> {
    property(element.as_ref(), "assignedSlot")
        .map(JsCast::unchecked_into)
        .or_else(|| element.parent_element())
        .or_else(|| shadow_host(&element.get_root_node()))
}

pub(super) fn ancestors(element: &Element) -> impl Iterator<Item = Element> {
    successors(Some(element.clone()), parent)
}

pub(super) fn shadow_scopes(root: &Element) -> Vec<ShadowBoundary> {
    let mut scopes: Vec<ShadowBoundary> = Vec::new();
    for ancestor in ancestors(root) {
        for boundary in shadow_roots_outward(&ancestor.get_root_node()) {
            if !scopes.iter().any(|scope| scope.root == boundary.root) {
                scopes.push(boundary);
            }
        }
    }
    scopes
}

pub(super) fn contains(root: &Element, target: &Element) -> bool {
    ancestors(target).any(|ancestor| ancestor == *root)
}

pub(super) fn active_element(doc: &Document, known_scopes: &[ShadowBoundary]) -> Option<Element> {
    let mut active = deep_active_element(Some(doc))?;
    // Closed roots are visible only to traps mounted inside them. Use those
    // known scopes too, so a covering trap sees the actual nested owner.
    while let Some(inner) = open_shadow(&active)
        .or_else(|| {
            known_scopes
                .iter()
                .find(|scope| scope.host == active)
                .map(|scope| scope.root.clone())
        })
        .and_then(|scope| element(property(scope.as_ref(), "activeElement")?))
    {
        active = inner;
    }
    Some(active)
}

pub(super) fn is_event_inside(event: &Event, root: &Element, active: &Element) -> bool {
    let path = event.composed_path();
    if path.includes(root.as_ref(), 0) {
        return true;
    }
    // The outer listener cannot see a closed root in composedPath. Use the
    // closed host only when the actual focus is in this trap.
    contains(root, active)
        && shadow_scopes(root).iter().any(|scope| {
            property(scope.root.as_ref(), "mode")
                .and_then(|mode| mode.as_string())
                .as_deref()
                == Some("closed")
                && path.includes(scope.host.as_ref(), 0)
        })
}

pub(super) fn focus(element: &Element) -> bool {
    if !element.is_connected() {
        return false;
    }
    let Some(focus) = method(element.as_ref(), "focus") else {
        return false;
    };
    if focus.call0(element.as_ref()).is_err() {
        return false;
    }
    // Document.activeElement is retargeted to the host for shadow descendants.
    let target: &JsValue = element.as_ref();
    property(element.get_root_node().as_ref(), "activeElement")
        .is_some_and(|active| &active == target)
}

fn children(node: &Node) -> Vec<Element> {
    successors(node.first_child(), Node::next_sibling)
        .filter_map(|child| element(child.into()))
        .collect()
}

fn composed_children(parent: &Element) -> (Vec<Element>, bool) {
    if let Some(shadow) = open_shadow(parent) {
        return (children(&shadow), true);
    }
    // Use the slot's live assignment rather than walking its unrendered fallback.
    if let Some(assigned) = method(parent.as_ref(), "assignedNodes")
        .and_then(|assigned| assigned.call0(parent.as_ref()).ok())
        .and_then(|assigned| assigned.dyn_into::<Array>().ok())
    {
        let children = if assigned.length() == 0 {
            children(parent)
        } else {
            assigned.iter().filter_map(element).collect()
        };
        return (children, true);
    }
    (children(parent), false)
}

pub(super) struct Descendant {
    pub(super) element: Element,
    scope: Option<usize>,
}

pub(super) struct Descendants {
    pending: Vec<Descendant>,
    next_index: usize,
}

impl Descendants {
    pub(super) fn new(root: &Element) -> Self {
        let mut descendants = Self {
            pending: Vec::new(),
            next_index: 0,
        };
        descendants.push_children(composed_children(root).0, None);
        descendants
    }

    fn push_children(&mut self, children: Vec<Element>, scope: Option<usize>) {
        self.pending.extend(
            children
                .into_iter()
                .rev()
                .map(|element| Descendant { element, scope }),
        );
    }
}

impl Iterator for Descendants {
    type Item = Descendant;

    fn next(&mut self) -> Option<Self::Item> {
        let next = self.pending.pop()?;
        let (children, is_scope_owner) = composed_children(&next.element);
        let scope = if is_scope_owner {
            Some(self.next_index)
        } else {
            next.scope
        };
        self.push_children(children, scope);
        self.next_index += 1;
        Some(next)
    }
}

fn tab_index(element: &Element) -> f64 {
    property(element.as_ref(), "tabIndex")
        .and_then(|index| index.as_f64())
        .unwrap_or_default()
}

fn is_editable(element: &Element) -> bool {
    property(element.as_ref(), "isContentEditable").and_then(|value| value.as_bool()) == Some(true)
}

pub(super) fn is_focusable(element: &Element, view: &Window) -> bool {
    if !matches(element, FOCUSABLE)
        || method(element.as_ref(), "focus").is_none()
        || matches(element, ":disabled")
        || ancestors(element).any(|ancestor| matches(&ancestor, EXCLUDED))
        || (element.has_attribute("tabindex") && tab_index(element) < 0.0)
    {
        return false;
    }
    if element.has_attribute("contenteditable")
        && !element.has_attribute("tabindex")
        && (!is_editable(element)
            || element
                .parent_element()
                .is_some_and(|parent| is_editable(&parent)))
    {
        return false;
    }
    let has_rect = if element.local_name() == "dialog" && !is_dialog_shown(element) {
        // A closed dialog can remain in flow and contain a real focus target.
        is_displayed_while_closed(element)
    } else {
        method(element.as_ref(), "getClientRects")
            .and_then(|rects| rects.call0(element.as_ref()).ok())
            .and_then(|rects| property(&rects, "length")?.as_f64())
            .is_some_and(|length| length > 0.0)
    };
    (has_rect || matches(element, "area[href]"))
        && view
            .get_computed_style(element)
            .ok()
            .flatten()
            .and_then(|style| style.get_property_value("visibility").ok())
            .as_deref()
            == Some("visible")
}

fn is_checked(element: &Element) -> bool {
    property(element.as_ref(), "checked").and_then(|value| value.as_bool()) == Some(true)
}

pub(super) fn tab_stops<'a>(
    elements: &'a [Descendant],
    active: &Element,
    view: &Window,
) -> Vec<(usize, &'a Element)> {
    let candidates: Vec<_> = elements
        .iter()
        .map(|node| &node.element)
        .enumerate()
        .filter(|(_, element)| is_focusable(element, view))
        .collect();
    let mut stops: Vec<_> = candidates
        .iter()
        .copied()
        .filter(|(_, element)| {
            let Some(name) = element
                .get_attribute("name")
                .filter(|name| !name.is_empty())
            else {
                return true;
            };
            if !matches(element, "input[type=\"radio\"]") {
                return true;
            }
            let form = property(element.as_ref(), "form");
            let scope = element.get_root_node();
            let is_same_group = |other: &Element| {
                matches(other, "input[type=\"radio\"]")
                    && other.get_attribute("name").as_ref() == Some(&name)
                    && property(other.as_ref(), "form") == form
                    && other.get_root_node() == scope
            };
            if is_same_group(active) {
                return *element == active;
            }
            is_checked(element)
                || !candidates
                    .iter()
                    .any(|(_, other)| is_same_group(other) && is_checked(other))
        })
        .collect();
    // Hosts and slots insert a whole focus-navigation scope at their own
    // position. Positive tabindex values inside one do not reorder its siblings.
    stops.retain(|(index, _)| {
        successors(elements[*index].scope, |index| elements[*index].scope).all(|index| {
            let owner = &elements[index].element;
            !owner.has_attribute("tabindex") || tab_index(owner) >= 0.0
        })
    });
    stops.sort_by_cached_key(|(index, _)| {
        let mut priority: Vec<_> = successors(Some(*index), |index| elements[*index].scope)
            .map(|index| {
                let order = (tab_index(&elements[index].element) as i32).max(0);
                (order == 0, order, index)
            })
            .collect();
        priority.reverse();
        priority
    });
    stops
}
