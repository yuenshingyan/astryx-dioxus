//! Astryx `utils/selectionLock.ts` at 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`.

mod ranges;

use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{CssStyleDeclaration, Document, Element, EventTarget, Node, Window};

use self::ranges::restore_ranges;
use super::flat_tree::{
    deep_active_element, parent_across_shadow, shadow_host_of, shadow_roots_outward,
};
use super::input_stream::{InputListenerOptions, InputSubscription, listen_input};
use super::node_type::{is_element, is_node};

pub(crate) use self::ranges::{SelectionRanges, selection_ranges_of};

const LOCK_PROPERTIES: [&str; 3] = [
    "-webkit-touch-callout",
    "-webkit-user-select",
    "user-select",
];

struct StyleLock {
    element: Element,
    count: usize,
    saved: Vec<(String, String, String)>,
}

thread_local! {
    static LOCKS: RefCell<Vec<StyleLock>> = const { RefCell::new(Vec::new()) };
}

pub(crate) fn style_of(element: &Element) -> Option<CssStyleDeclaration> {
    let style = Reflect::get(element, &"style".into()).ok()?;
    style.is_object().then(|| style.unchecked_into())
}

pub(crate) fn is_text_entry(target: Option<&Node>) -> bool {
    let element = target.and_then(|node| {
        if is_element(node.as_ref()) {
            Some(node.clone().unchecked_into::<Element>())
        } else {
            node.parent_element()
        }
    });
    let Some(element) = element else { return false };
    if element.local_name() == "textarea" {
        return true;
    }
    if element.local_name() == "input" {
        let kind = Reflect::get(&element, &"type".into())
            .ok()
            .and_then(|value| value.as_string())
            .unwrap_or_default();
        return matches!(
            kind.as_str(),
            "text" | "search" | "email" | "url" | "tel" | "password" | "number"
        );
    }
    Reflect::get(&element, &"isContentEditable".into())
        .ok()
        .and_then(|value| value.as_bool())
        == Some(true)
}

/// Refcounted selection/callout styles; all original priorities are restored.
struct LockedStyles(Vec<Element>);

impl LockedStyles {
    fn acquire(elements: &[Element]) -> Result<Self, JsValue> {
        let mut hold = Self(Vec::new());
        for element in elements {
            let Some(style) = style_of(element) else {
                continue;
            };
            let is_existing = LOCKS.with(|locks| {
                let mut locks = locks.borrow_mut();
                if let Some(lock) = locks.iter_mut().find(|lock| lock.element == *element) {
                    lock.count += 1;
                    true
                } else {
                    false
                }
            });
            if !is_existing {
                let saved = LOCK_PROPERTIES
                    .iter()
                    .map(|name| {
                        Ok((
                            (*name).into(),
                            style.get_property_value(name)?,
                            style.get_property_priority(name),
                        ))
                    })
                    .collect::<Result<Vec<_>, JsValue>>()?;
                LOCKS.with(|locks| {
                    locks.borrow_mut().push(StyleLock {
                        element: element.clone(),
                        count: 1,
                        saved,
                    })
                });
            }
            hold.0.push(element.clone());
            if !is_existing {
                for name in LOCK_PROPERTIES {
                    style.set_property(name, "none")?;
                }
            }
        }
        Ok(hold)
    }
}

impl Drop for LockedStyles {
    fn drop(&mut self) {
        for element in &self.0 {
            let saved = LOCKS.with(|locks| {
                let mut locks = locks.borrow_mut();
                let index = locks.iter().position(|lock| lock.element == *element)?;
                locks[index].count -= 1;
                (locks[index].count == 0).then(|| locks.remove(index).saved)
            });
            if let (Some(saved), Some(style)) = (saved, style_of(element)) {
                for (name, value, priority) in saved {
                    if value.is_empty() {
                        let _ = style.remove_property(&name);
                    } else {
                        let _ = style.set_property_with_priority(&name, &value, &priority);
                    }
                }
            }
        }
    }
}

fn refuse_selection(element: &Element) -> Result<InputSubscription, JsValue> {
    listen_input(
        element.unchecked_ref::<EventTarget>(),
        "selectstart",
        |event| {
            if !is_text_entry(
                event
                    .target()
                    .as_ref()
                    .filter(|target| is_node(target.as_ref()))
                    .map(|target| target.unchecked_ref::<Node>()),
            ) {
                event.prevent_default();
            }
            Ok(())
        },
        InputListenerOptions::default(),
    )
}

/// The claimed mouse/pen drag owns a page-level selection hold until teardown.
pub(crate) struct DragSelectionHold {
    styles: Option<LockedStyles>,
    element_listeners: Vec<InputSubscription>,
    _page_listeners: Vec<InputSubscription>,
    kept: Rc<RefCell<SelectionRanges>>,
    view: Window,
}

impl DragSelectionHold {
    /// Element styles end at the lift. Page listeners survive its mouseup/click
    /// task; the host drops this hold on the next timer, or immediately on detach.
    pub(crate) fn lift(&mut self) {
        self.styles.take();
        self.element_listeners.clear();
    }

    pub(crate) fn keep_lift_selection(&self) {
        *self.kept.borrow_mut() = selection_ranges_of(&self.view);
    }
}

pub(crate) fn lock_drag_selection(
    elements: &[Element],
    view: &Window,
    kept: SelectionRanges,
) -> Result<DragSelectionHold, JsValue> {
    let styles = LockedStyles::acquire(elements)?;
    let kept = Rc::new(RefCell::new(kept));
    let restore_view = view.clone();
    let restore_kept = kept.clone();
    let restore = move || {
        if !is_text_entry(
            deep_active_element(restore_view.document().as_ref())
                .as_ref()
                .map(|element| element.unchecked_ref()),
        ) {
            restore_ranges(&restore_view, &restore_kept.borrow());
        }
    };
    restore();
    let element_listeners = elements
        .iter()
        .map(refuse_selection)
        .collect::<Result<Vec<_>, _>>()?;
    let page_listeners = vec![
        listen_input(
            view.unchecked_ref(),
            "selectstart",
            |event| {
                if !is_text_entry(
                    event
                        .target()
                        .as_ref()
                        .filter(|target| is_node(target.as_ref()))
                        .map(|target| target.unchecked_ref::<Node>()),
                ) {
                    event.prevent_default();
                }
                Ok(())
            },
            InputListenerOptions {
                is_capture: true,
                ..InputListenerOptions::default()
            },
        )?,
        listen_input(
            view.unchecked_ref(),
            "selectionchange",
            move |_| {
                restore();
                Ok(())
            },
            InputListenerOptions {
                is_capture: true,
                is_passive: true,
                ..InputListenerOptions::default()
            },
        )?,
    ];
    Ok(DragSelectionHold {
        styles: Some(styles),
        element_listeners,
        _page_listeners: page_listeners,
        kept,
        view: view.clone(),
    })
}

pub(crate) fn starts_on_selectable_text(
    document: &Document,
    x: f64,
    y: f64,
    target: Option<&Node>,
) -> bool {
    if is_text_entry(target) {
        return true;
    }
    let mut at = target.cloned();
    while let Some(node) = at {
        if is_element(node.as_ref()) && node.unchecked_ref::<Element>().local_name() == "button" {
            return false;
        }
        at = parent_across_shadow(&node);
    }
    let query = Reflect::get(document, &"caretPositionFromPoint".into())
        .ok()
        .and_then(|value| value.dyn_into::<Function>().ok());
    let roots = Array::new();
    if let Some(target) = target {
        let own = Reflect::get(target, &"shadowRoot".into())
            .ok()
            .filter(|value| !value.is_null_or_undefined());
        if let Some(own) = own {
            roots.push(&own);
        }
        for boundary in shadow_roots_outward(&target.get_root_node()) {
            if Reflect::get(&boundary.root, &"mode".into())
                .ok()
                .and_then(|value| value.as_string())
                .as_deref()
                == Some("open")
            {
                roots.push(&boundary.root);
            }
        }
    }
    let options = Object::new();
    let _ = Reflect::set(&options, &"shadowRoots".into(), &roots);
    let caret = query.and_then(|query| query.call3(document, &x.into(), &y.into(), &options).ok());
    let boundary = if let Some(caret) = caret.filter(|value| !value.is_null_or_undefined()) {
        Some((
            Reflect::get(&caret, &"offsetNode".into()).ok(),
            Reflect::get(&caret, &"offset".into()).ok(),
        ))
    } else {
        Reflect::get(document, &"caretRangeFromPoint".into())
            .ok()
            .and_then(|value| value.dyn_into::<Function>().ok())
            .and_then(|query| query.call2(document, &x.into(), &y.into()).ok())
            .filter(|value| !value.is_null_or_undefined())
            .map(|range| {
                (
                    Reflect::get(&range, &"startContainer".into()).ok(),
                    Reflect::get(&range, &"startOffset".into()).ok(),
                )
            })
    };
    let Some((Some(node), Some(offset))) = boundary else {
        return false;
    };
    let Some(offset) = offset.as_f64() else {
        return false;
    };
    if !is_node(&node) {
        return false;
    }
    let node = node.unchecked_into::<Node>();
    if node.node_type() != Node::TEXT_NODE
        || node
            .text_content()
            .is_none_or(|text| text.trim().is_empty())
    {
        return false;
    }
    let Some(element) = node.parent_element().or_else(|| {
        node.parent_node()
            .and_then(|parent| shadow_host_of(&parent))
    }) else {
        return false;
    };
    let style = document
        .default_view()
        .and_then(|view| view.get_computed_style(&element).ok().flatten());
    if style.is_none_or(|style| {
        ["user-select", "-webkit-user-select"]
            .iter()
            .any(|name| style.get_property_value(name).ok().as_deref() == Some("none"))
    }) {
        return false;
    }
    ranges::character_contains(document, &node, offset as u32, x, y)
}
