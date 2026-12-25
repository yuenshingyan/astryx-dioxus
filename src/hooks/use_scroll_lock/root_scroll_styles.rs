use wasm_bindgen::JsCast;
use web_sys::{Element, Window};

use super::bindings::{CssDeclaration, ScrollElement, ScrollWindow};

const IMPORTANT: &str = "important";

pub(super) struct RootScrollStyles {
    _overflow: Option<InlineStyles>,
    _root_overscroll: Option<InlineStyles>,
    _body_overscroll: Option<InlineStyles>,
}

impl RootScrollStyles {
    pub(super) fn hold(root: &Element, body: Option<&Element>, view: &Window) -> Self {
        let view: &ScrollWindow = view.unchecked_ref();
        // Don't stop body overflow from propagating to the viewport by making the
        // root a separate scroller.
        let target = body
            .filter(|body| {
                overflow_is_visible(view, root) == Some(true)
                    && overflow_is_visible(view, body) == Some(false)
            })
            .unwrap_or(root);
        Self {
            _overflow: InlineStyles::hold(
                target,
                [("overflow-x", "hidden"), ("overflow-y", "hidden")],
            ),
            _root_overscroll: InlineStyles::hold(root, [("overscroll-behavior-y", "none")]),
            _body_overscroll: body
                .and_then(|body| InlineStyles::hold(body, [("overscroll-behavior-y", "none")])),
        }
    }
}

fn overflow_is_visible(view: &ScrollWindow, element: &Element) -> Option<bool> {
    let style = view.computed_style(element).ok().flatten()?;
    Some(style.value("overflow-x") == "visible" && style.value("overflow-y") == "visible")
}

pub(super) struct InlineStyles {
    style: CssDeclaration,
    saved: Vec<SavedProperty>,
}

struct SavedProperty {
    name: &'static str,
    held: String,
    value: String,
    priority: String,
}

impl InlineStyles {
    pub(super) fn hold<const N: usize>(
        element: &Element,
        declarations: [(&'static str, &str); N],
    ) -> Option<Self> {
        let style = element.unchecked_ref::<ScrollElement>().style()?;
        let original = declarations.map(|(name, _)| (style.value(name), style.priority(name)));
        let saved = declarations
            .into_iter()
            .zip(original)
            .filter_map(|((name, requested), (value, priority))| {
                style.set_property(name, requested, IMPORTANT).ok()?;
                // CSSOM can round a length when serializing it back to CSS text.
                Some(SavedProperty {
                    name,
                    held: style.value(name),
                    value,
                    priority,
                })
            })
            .collect();
        Some(Self { style, saved })
    }
}

impl Drop for InlineStyles {
    fn drop(&mut self) {
        for property in &self.saved {
            // Restore only declarations still owned by this hold.
            if self.style.value(property.name) == property.held
                && self.style.priority(property.name) == IMPORTANT
            {
                let _ = self
                    .style
                    .set_property(property.name, &property.value, &property.priority);
            }
        }
    }
}
