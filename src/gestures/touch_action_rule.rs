//! Astryx `gestures/touchActionRule.ts` at 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`.

use std::cell::RefCell;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::{Element, Node};

pub(crate) const TOUCH_ACTION_ATTRIBUTE: &str = "data-astryx-touch-action";

struct Sheet {
    root: Node,
    style: Element,
    values: Vec<String>,
    marked: Vec<Element>,
}

thread_local! {
    static SHEETS: RefCell<Vec<Sheet>> = const { RefCell::new(Vec::new()) };
}

/// A zero-specificity reset-layer rule leaves every author rule in force.
pub(crate) fn mark_touch_action(element: &Element, value: &str) -> Result<bool, JsValue> {
    if !element.is_connected() {
        return Ok(false);
    }
    // Only values derived by the runtime enter a stylesheet.
    if !value.split_whitespace().all(|part| {
        matches!(
            part,
            "auto"
                | "none"
                | "manipulation"
                | "pan-x"
                | "pan-y"
                | "pinch-zoom"
                | "pan-left"
                | "pan-right"
                | "pan-up"
                | "pan-down"
        )
    }) {
        return Err(JsValue::from_str("Invalid derived gesture touch-action"));
    }
    let root = element.get_root_node();
    let Some(document) = element.owner_document() else {
        return Ok(false);
    };
    SHEETS.with(|sheets| {
        let mut sheets = sheets.borrow_mut();
        // Moving between roots must release the old root even if it is detached.
        for sheet in sheets.iter_mut().filter(|sheet| sheet.root != root) {
            sheet.marked.retain(|marked| marked != element);
        }
        sheets.retain(|sheet| {
            if sheet.marked.is_empty() {
                sheet.style.remove();
                false
            } else {
                true
            }
        });
        let index = if let Some(index) = sheets.iter().position(|sheet| sheet.root == root) {
            index
        } else {
            let style = document.create_element("style")?;
            let parent: Node = if root.node_type() == Node::DOCUMENT_NODE {
                document
                    .query_selector("head")?
                    .or_else(|| document.document_element())
                    .ok_or_else(|| {
                        JsValue::from_str("Gesture touch-action rule has no document root")
                    })?
                    .unchecked_into()
            } else {
                root.clone()
            };
            parent.append_child(&style)?;
            sheets.push(Sheet {
                root,
                style,
                values: Vec::new(),
                marked: Vec::new(),
            });
            sheets.len() - 1
        };
        let sheet = &mut sheets[index];
        if !sheet.values.iter().any(|existing| existing == value) {
            sheet.values.push(value.into());
            let rules = sheet
                .values
                .iter()
                .map(|value| {
                    format!(
                        ":where([{TOUCH_ACTION_ATTRIBUTE}=\"{value}\"]){{touch-action:{value}}}"
                    )
                })
                .collect::<String>();
            sheet
                .style
                .set_text_content(Some(&format!("@layer reset{{{rules}}}")));
        }
        element.set_attribute(TOUCH_ACTION_ATTRIBUTE, value)?;
        if !sheet.marked.contains(element) {
            sheet.marked.push(element.clone());
        }
        Ok(true)
    })
}

pub(crate) fn unmark_touch_action(element: &Element) {
    let _ = element.remove_attribute(TOUCH_ACTION_ATTRIBUTE);
    SHEETS.with(|sheets| {
        let mut sheets = sheets.borrow_mut();
        for sheet in sheets.iter_mut() {
            sheet.marked.retain(|marked| marked != element);
        }
        sheets.retain(|sheet| {
            if sheet.marked.is_empty() {
                sheet.style.remove();
                false
            } else {
                true
            }
        });
    });
}
