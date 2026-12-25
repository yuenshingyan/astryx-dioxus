use wasm_bindgen::JsCast;
use web_sys::js_sys::JsString;
use web_sys::{Element, HtmlElement, HtmlInputElement, KeyboardEvent};

use super::super::ListFocusOrientation;
use super::platform::{TextArea, rect, scroll_by_page};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Step {
    Forward,
    Backward,
}

impl Step {
    fn indices(self, len: usize) -> impl Iterator<Item = usize> {
        (0..len).map(move |index| match self {
            Self::Forward => index,
            Self::Backward => len - 1 - index,
        })
    }

    fn offset(self, index: usize, len: usize, wrap: bool) -> Option<usize> {
        match self {
            Self::Forward if index + 1 < len => Some(index + 1),
            Self::Backward if index > 0 => Some(index - 1),
            _ if wrap => self.indices(len).next(),
            _ => None,
        }
    }

    pub(super) fn edge_items(self, items: &[HtmlElement]) -> impl Iterator<Item = &HtmlElement> {
        self.indices(items.len()).map(|index| &items[index])
    }

    pub(super) fn adjacent(
        self,
        items: &[HtmlElement],
        current: Option<usize>,
        wrap: bool,
    ) -> Option<&HtmlElement> {
        self.walk(items.len(), current, wrap)
            .map(|index| &items[index])
            .find(|item| !is_disabled(item))
    }

    fn walk(self, len: usize, current: Option<usize>, wrap: bool) -> impl Iterator<Item = usize> {
        let start = if let Some(index) = current {
            self.offset(index, len, wrap)
        } else {
            self.indices(len).next()
        };
        std::iter::successors(start, move |index| self.offset(*index, len, wrap)).take(len)
    }

    pub(super) fn page(
        self,
        root: &Element,
        items: &[HtmlElement],
        current: Option<usize>,
    ) -> Option<usize> {
        let enabled: Vec<_> = self
            .indices(items.len())
            .filter(|&index| !is_disabled(&items[index]))
            .collect();
        let edge = *enabled.last()?;
        let height = root.client_height();
        if root.scroll_height() <= height
            || matches!(
                style_property(root, "overflow-y").as_deref(),
                Some("visible" | "clip")
            )
        {
            return Some(edge);
        }
        if current.is_none() && self == Self::Backward {
            return Some(edge);
        }

        let is_ahead = |index: usize| {
            current.is_none_or(|current| match self {
                Self::Forward => index > current,
                Self::Backward => index < current,
            })
        };
        let visible = || {
            let top = rect(root).top() + f64::from(root.client_top());
            let bottom = top + f64::from(height);
            let mut count = 0_usize;
            let mut edge = None;
            for index in enabled.iter().copied().filter(|&index| {
                let rect = rect(&items[index]);
                rect.height() > 0.0 && rect.top() >= top - 0.5 && rect.bottom() <= bottom + 0.5
            }) {
                count += 1;
                edge = Some(index);
            }
            (edge.filter(|&index| is_ahead(index)), count)
        };

        if let (Some(index), _) = visible() {
            return Some(index);
        }
        if current == Some(edge) {
            return current;
        }
        // Measure the next viewport in this key event, even with CSS smooth scrolling.
        let height = f64::from(height);
        scroll_by_page(
            root,
            if self == Self::Forward {
                height
            } else {
                -height
            },
        );
        let (next, count) = visible();
        next.or_else(|| {
            // Tall or variable-height rows may leave no fully visible candidate.
            enabled
                .iter()
                .copied()
                .filter(|&index| is_ahead(index))
                .nth(count.saturating_sub(1))
        })
        .or(Some(edge))
    }
}

pub(super) enum Navigation {
    Adjacent(Step),
    Edge(Step),
    Page(Step),
}

impl Navigation {
    pub(super) fn for_key(
        root: &Element,
        orientation: ListFocusOrientation,
        has_home_end: bool,
        has_paging: bool,
        key: &str,
    ) -> Option<Self> {
        match key {
            "ArrowDown" if orientation != ListFocusOrientation::Horizontal => {
                Some(Self::Adjacent(Step::Forward))
            }
            "ArrowUp" if orientation != ListFocusOrientation::Horizontal => {
                Some(Self::Adjacent(Step::Backward))
            }
            "ArrowLeft" | "ArrowRight" if orientation != ListFocusOrientation::Vertical => {
                Some(Self::Adjacent(inline_step(root, key)))
            }
            "Home" if has_home_end => Some(Self::Edge(Step::Forward)),
            "End" if has_home_end => Some(Self::Edge(Step::Backward)),
            "PageDown" if has_paging => Some(Self::Page(Step::Forward)),
            "PageUp" if has_paging => Some(Self::Page(Step::Backward)),
            _ => None,
        }
    }
}

/// The menu owner provides its own scoped, visible rows. Disabled rows remain
/// in this traversal, but the owner independently guards activation.
pub(crate) fn menu_destination<'a>(
    root: &Element,
    rows: &'a [HtmlElement],
    current: Option<usize>,
    key: &str,
    label: impl Fn(&HtmlElement) -> String,
) -> Option<&'a HtmlElement> {
    let indices = match Navigation::for_key(root, ListFocusOrientation::Vertical, true, false, key)
    {
        Some(Navigation::Adjacent(step)) => {
            return step
                .walk(rows.len(), current, true)
                .next()
                .map(|index| &rows[index]);
        }
        Some(Navigation::Edge(step)) => return step.edge_items(rows).next(),
        Some(Navigation::Page(_)) => return None,
        None if key.chars().count() == 1 => Step::Forward.walk(rows.len(), current, true),
        None => return None,
    };
    let query = String::from(JsString::from(key).to_locale_lower_case(None));
    indices.map(|index| &rows[index]).find(|row| {
        String::from(JsString::from(label(row).trim()).to_locale_lower_case(None))
            .starts_with(&query)
    })
}

pub(super) fn is_disabled(item: &HtmlElement) -> bool {
    item.matches(":disabled,[disabled],[aria-disabled=\"true\"]")
        .unwrap_or(false)
}

pub(super) fn style_property(element: &Element, property: &str) -> Option<String> {
    element
        .owner_document()?
        .default_view()?
        .get_computed_style(element)
        .ok()??
        .get_property_value(property)
        .ok()
}

fn inline_step(element: &Element, key: &str) -> Step {
    let is_rtl = style_property(element, "direction").as_deref() == Some("rtl");
    if (key == "ArrowLeft") == is_rtl {
        Step::Forward
    } else {
        Step::Backward
    }
}

pub(super) fn defers_to_editor(target: Option<&Element>, event: &KeyboardEvent, key: &str) -> bool {
    let Some(target) = target.and_then(JsCast::dyn_ref::<HtmlElement>) else {
        return false;
    };
    // Even empty rich-text editors own movement: visual boundaries aren't reliable.
    if target.is_content_editable() {
        return true;
    }
    let (start, end, value) = match target.tag_name().as_str() {
        "TEXTAREA" => {
            let target: &TextArea = target.unchecked_ref();
            (
                Some(target.selection_start()),
                Some(target.selection_end()),
                target.value(),
            )
        }
        "INPUT" => {
            let target: &HtmlInputElement = target.unchecked_ref();
            if !matches!(
                target.type_().as_str(),
                "text" | "search" | "url" | "tel" | "email" | "password" | "number"
            ) {
                return false;
            }
            (
                target.selection_start().ok().flatten(),
                target.selection_end().ok().flatten(),
                target.value(),
            )
        }
        _ => return false,
    };
    let Some(start) = start else {
        return true;
    };
    if event.shift_key() || Some(start) != end {
        return true;
    }
    // Browser selection offsets are UTF-16 code units, not UTF-8 bytes.
    let is_before_end = (start as usize) < value.encode_utf16().count();
    match key {
        "ArrowUp" | "Home" => start > 0,
        "ArrowDown" | "End" => is_before_end,
        "ArrowLeft" | "ArrowRight" => match inline_step(target, key) {
            Step::Forward => is_before_end,
            Step::Backward => start > 0,
        },
        _ => false,
    }
}
