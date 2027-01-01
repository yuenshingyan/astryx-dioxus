use wasm_bindgen::JsCast;
use web_sys::js_sys::Array;
use web_sys::{Document, Element, Node};

use crate::motion::presentation::offsets::{
    presented_elements, presented_offset_of, resolve_presented,
};
use crate::utils::flat_tree::contains_along_flat_tree;
use crate::utils::input_age::ms_since_input;
use crate::utils::node_type::is_element;
use crate::utils::touch_queries::is_ios_webkit;

use super::dom::{invoke, property};

fn drawn_at(document: &Document, x: f64, y: f64) -> Option<Element> {
    let mut hit = invoke(document, "elementFromPoint", &[x.into(), y.into()])
        .ok()
        .filter(is_element)?
        .unchecked_into::<Element>();
    loop {
        let root = property(&hit, "shadowRoot");
        if root.is_null_or_undefined() {
            return Some(hit);
        }
        let next = invoke(&root, "elementFromPoint", &[x.into(), y.into()])
            .ok()
            .filter(is_element)
            .map(JsCast::unchecked_into::<Element>);
        match next {
            Some(next) if next != hit => hit = next,
            _ => return Some(hit),
        }
    }
}

pub(super) fn presented_target(
    document: &Document,
    native: Option<Node>,
    x: f64,
    y: f64,
    time: f64,
) -> Option<Node> {
    if !document.default_view().as_ref().is_some_and(is_ios_webkit) {
        return native;
    }
    let movers: Vec<Element> = presented_elements()
        .iter()
        .filter(is_element)
        .map(JsCast::unchecked_into::<Element>)
        .filter(|element: &Element| {
            element.is_connected() && element.owner_document().as_ref() == Some(document)
        })
        .filter(|element| {
            let (x, y) = presented_offset_of(element, None);
            x.abs() >= 0.5 || y.abs() >= 0.5
        })
        .collect();
    if movers.is_empty() {
        return native;
    }
    let values = Array::new();
    for mover in &movers {
        values.push(mover);
    }
    resolve_presented(&values);
    let mut hit = drawn_at(document, x, y);
    let age = ms_since_input(time, document.as_ref());
    if age > 0.0 && age < 1000.0 {
        let under = hit.as_ref().and_then(|hit| {
            movers
                .iter()
                .find(|mover| contains_along_flat_tree(mover, hit))
        });
        let mut has_landed = false;
        for mover in &movers {
            let (dx, dy) = presented_offset_of(mover, Some(time));
            if dx.abs() < 0.5 && dy.abs() < 0.5 {
                continue;
            }
            let landed = drawn_at(document, x - dx, y - dy);
            if landed
                .as_ref()
                .is_some_and(|landed| contains_along_flat_tree(mover, landed))
            {
                hit = landed;
                has_landed = true;
                break;
            }
        }
        if !has_landed
            && under.is_some_and(|mover| {
                let (dx, dy) = presented_offset_of(mover, Some(time));
                dx.abs() >= 0.5 || dy.abs() >= 0.5
            })
        {
            hit = invoke(document, "elementsFromPoint", &[x.into(), y.into()])
                .ok()
                .and_then(|values| {
                    Array::from(&values)
                        .iter()
                        .filter(is_element)
                        .map(JsCast::unchecked_into::<Element>)
                        .find(|element| {
                            !movers
                                .iter()
                                .any(|mover| contains_along_flat_tree(mover, element))
                        })
                });
        }
    }
    let Some(hit) = hit else { return native };
    if movers.iter().any(|mover| {
        contains_along_flat_tree(mover, &hit)
            || native
                .as_ref()
                .is_some_and(|node| contains_along_flat_tree(mover, node))
    }) {
        Some(hit.unchecked_into())
    } else {
        native
    }
}
