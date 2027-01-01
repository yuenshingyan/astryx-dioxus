use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Document, Node, Window};

use crate::utils::flat_tree::shadow_roots_outward;
use crate::utils::node_type::is_node;

#[derive(Clone)]
struct BoundaryRange {
    start: Node,
    start_offset: u32,
    end: Node,
    end_offset: u32,
    // A live range follows a render's edits; a cross-root range stays static.
    live: JsValue,
}

#[derive(Clone, Default)]
pub(crate) struct SelectionRanges(Vec<BoundaryRange>);

fn get(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &name.into()).unwrap_or(JsValue::UNDEFINED)
}

fn call(value: &JsValue, name: &str, args: &[JsValue]) -> Option<JsValue> {
    let method = get(value, name).dyn_into::<Function>().ok()?;
    let array = Array::new();
    for arg in args {
        array.push(arg);
    }
    method.apply(value, &array).ok()
}

fn node_value(value: JsValue) -> Option<Node> {
    is_node(&value).then(|| value.unchecked_into())
}

fn boundary_range(range: JsValue) -> Option<BoundaryRange> {
    Some(BoundaryRange {
        start: node_value(get(&range, "startContainer"))?,
        start_offset: get(&range, "startOffset").as_f64()? as u32,
        end: node_value(get(&range, "endContainer"))?,
        end_offset: get(&range, "endOffset").as_f64()? as u32,
        live: range,
    })
}

fn create_range(
    document: &Document,
    start: &Node,
    start_offset: u32,
    end: &Node,
    end_offset: u32,
) -> Option<JsValue> {
    let range = call(document, "createRange", &[])?;
    call(
        &range,
        "setStart",
        &[start.clone().into(), start_offset.into()],
    )?;
    call(&range, "setEnd", &[end.clone().into(), end_offset.into()])?;
    Some(range)
}

fn read_ranges(selection: &JsValue, known: &[Node]) -> Vec<JsValue> {
    let composed = get(selection, "getComposedRanges");
    if let Some(composed) = composed.dyn_ref::<Function>() {
        let mut roots = known.to_vec();
        loop {
            let root_values = Array::new();
            for root in &roots {
                root_values.push(root);
            }
            let options = Object::new();
            let _ = Reflect::set(&options, &"shadowRoots".into(), &root_values);
            let ranges = composed
                .call1(selection, &options)
                .or_else(|_| composed.apply(selection, &root_values));
            let Ok(ranges) = ranges else { break };
            let ranges = Array::from(&ranges);
            let mut found = Vec::new();
            for range in ranges.iter() {
                for (node_name, offset_name) in [
                    ("startContainer", "startOffset"),
                    ("endContainer", "endOffset"),
                ] {
                    let Some(node) = node_value(get(&range, node_name)) else {
                        continue;
                    };
                    let offset = get(&range, offset_name).as_f64().unwrap_or(0.0) as u32;
                    for index in [Some(offset), offset.checked_sub(1)].into_iter().flatten() {
                        if let Some(child) = node.child_nodes().item(index) {
                            let root = get(&child, "shadowRoot");
                            if let Some(root) = node_value(root)
                                && !roots.contains(&root)
                                && !found.contains(&root)
                            {
                                found.push(root);
                            }
                        }
                    }
                }
            }
            if found.is_empty() {
                return ranges.iter().collect();
            }
            roots.extend(found);
        }
    }
    let count = get(selection, "rangeCount").as_f64().unwrap_or(0.0) as u32;
    (0..count)
        .filter_map(|index| call(selection, "getRangeAt", &[index.into()]))
        .collect()
}

pub(crate) fn selection_ranges_of(view: &Window) -> SelectionRanges {
    let selection = call(view, "getSelection", &[]).unwrap_or(JsValue::NULL);
    let ranges = read_ranges(&selection, &[])
        .into_iter()
        .filter(|range| get(range, "collapsed").as_bool() != Some(true))
        .filter_map(|range| {
            let range = boundary_range(range)?;
            let live = if range.start.get_root_node() == range.end.get_root_node() {
                range.start.owner_document().and_then(|doc| {
                    create_range(
                        &doc,
                        &range.start,
                        range.start_offset,
                        &range.end,
                        range.end_offset,
                    )
                })
            } else {
                None
            };
            Some(BoundaryRange {
                live: live.unwrap_or(range.live),
                ..range
            })
        })
        .collect();
    SelectionRanges(ranges)
}

fn current(range: &BoundaryRange) -> BoundaryRange {
    boundary_range(range.live.clone()).unwrap_or_else(|| range.clone())
}

fn equal(a: &BoundaryRange, b: &BoundaryRange) -> bool {
    a.start == b.start
        && a.start_offset == b.start_offset
        && a.end == b.end
        && a.end_offset == b.end_offset
}

fn valid(node: &Node, offset: u32) -> bool {
    let length = if matches!(node.node_type(), 3 | 4 | 8) {
        get(node, "length").as_f64().unwrap_or(0.0) as u32
    } else {
        node.child_nodes().length()
    };
    node.is_connected() && offset <= length
}

pub(super) fn restore_ranges(view: &Window, ranges: &SelectionRanges) {
    let Some(selection) =
        call(view, "getSelection", &[]).filter(|value| !value.is_null_or_undefined())
    else {
        return;
    };
    let kept: Vec<_> = ranges.0.iter().map(current).collect();
    if kept.iter().any(|range| {
        !valid(&range.start, range.start_offset) || !valid(&range.end, range.end_offset)
    }) {
        return;
    }
    let mut roots = Vec::new();
    for range in &kept {
        for node in [&range.start, &range.end] {
            for boundary in shadow_roots_outward(&node.get_root_node()) {
                if !roots.contains(&boundary.root) {
                    roots.push(boundary.root);
                }
            }
        }
    }
    let held: Vec<_> = read_ranges(&selection, &roots)
        .into_iter()
        .filter_map(boundary_range)
        .collect();
    if kept.len() == held.len() && kept.iter().zip(&held).all(|(a, b)| equal(a, b)) {
        return;
    }
    if let [only] = kept.as_slice()
        && call(
            &selection,
            "setBaseAndExtent",
            &[
                only.start.clone().into(),
                only.start_offset.into(),
                only.end.clone().into(),
                only.end_offset.into(),
            ],
        )
        .is_some()
    {
        return;
    }
    if kept.is_empty()
        && held
            .iter()
            .all(|range| range.start == range.end && range.start_offset == range.end_offset)
    {
        return;
    }
    let _ = call(&selection, "removeAllRanges", &[]);
    for range in &kept {
        if let Some(live) = range.start.owner_document().and_then(|doc| {
            create_range(
                &doc,
                &range.start,
                range.start_offset,
                &range.end,
                range.end_offset,
            )
        }) {
            let _ = call(&selection, "addRange", &[live]);
        }
    }
}

pub(super) fn character_contains(
    document: &Document,
    node: &Node,
    offset: u32,
    x: f64,
    y: f64,
) -> bool {
    let length = get(node, "length").as_f64().unwrap_or(0.0) as u32;
    for start in [offset.checked_sub(1), Some(offset)]
        .into_iter()
        .flatten()
        .filter(|start| *start < length)
    {
        let Some(range) = create_range(document, node, start, node, start + 1) else {
            continue;
        };
        let Some(rects) = call(&range, "getClientRects", &[]) else {
            continue;
        };
        if Array::from(&rects).iter().any(|rect| {
            let number = |name| get(&rect, name).as_f64().unwrap_or(f64::NAN);
            x >= number("left")
                && x <= number("right")
                && y >= number("top")
                && y <= number("bottom")
        }) {
            return true;
        }
    }
    false
}
