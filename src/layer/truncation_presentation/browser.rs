use std::cell::RefCell;
use std::rc::Rc;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Reflect};
use web_sys::{CssStyleDeclaration, Element, Window};

use super::transition::close_transition_keeps_shown;
use crate::layer::LayerPlacement;

const ANCHOR_NAME: &str = "anchor-name";
const IMPORTANT: &str = "important";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Element)]
    type PresentationElement;

    #[wasm_bindgen(method, structural, catch, js_name = showPopover)]
    fn show_popover(this: &PresentationElement) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = hidePopover)]
    fn hide_popover(this: &PresentationElement) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = getAnimations)]
    fn animations(this: &PresentationElement) -> Result<Array, JsValue>;

    #[wasm_bindgen(method, structural, js_name = getBoundingClientRect)]
    fn bounds(this: &PresentationElement) -> ClientRect;

    type ClientRect;

    #[wasm_bindgen(method, structural, getter)]
    fn left(this: &ClientRect) -> f64;

    #[wasm_bindgen(method, structural, getter)]
    fn right(this: &ClientRect) -> f64;

    #[wasm_bindgen(method, structural, getter)]
    fn top(this: &ClientRect) -> f64;

    #[wasm_bindgen(method, structural, getter)]
    fn bottom(this: &ClientRect) -> f64;

    type FinishedPromise;

    #[wasm_bindgen(method, structural, catch, js_name = then)]
    fn on_settle(
        this: &FinishedPromise,
        on_fulfilled: &JsValue,
        on_rejected: &JsValue,
    ) -> Result<(), JsValue>;
}

/// Owns the native geometry and exit lifetime of one retained truncation tip.
/// Tooltip owns its content, theme, portal placement, and visibility decisions.
pub(crate) struct TruncationPresentation {
    trigger: Element,
    tip: Element,
    tip_style: CssStyleDeclaration,
    anchor: Rc<RefCell<AnchorName>>,
    exit: Option<Rc<()>>,
    has_discrete_exit: bool,
}

impl TruncationPresentation {
    /// Takes ownership of the tip's eventual removal. The tip must have its
    /// renderer-assigned ID; callers attach it to the appropriate native host.
    pub(crate) fn new(
        trigger: &Element,
        tip: &Element,
        placement: LayerPlacement,
    ) -> Result<Self, JsValue> {
        if tip.id().is_empty() {
            return Err(JsValue::from_str("truncation tip needs an ID"));
        }
        let anchor = AnchorName::new(trigger, &tip.id())?;
        let tip_style = inline_style(tip)?;
        tip_style.set_property("position-anchor", &anchor.name)?;
        let presentation = Self {
            trigger: trigger.clone(),
            tip: tip.clone(),
            tip_style,
            anchor: Rc::new(RefCell::new(anchor)),
            exit: None,
            has_discrete_exit: false,
        };
        presentation.set_placement(placement)?;
        Ok(presentation)
    }

    /// Updates the CSS placement used by the native anchor layout rules.
    pub(crate) fn set_placement(&self, placement: LayerPlacement) -> Result<(), JsValue> {
        self.tip.set_attribute("data-placement", placement.as_str())
    }

    /// Opens and measures the settled surface, returning whether it opened.
    pub(crate) fn show(&mut self) -> Result<bool, JsValue> {
        self.exit = None;
        if !self.is_open() {
            self.has_discrete_exit = self.computed_style().is_some_and(|style| {
                close_transition_keeps_shown(
                    &css_value(&style, "transition-property"),
                    &css_value(&style, "transition-behavior"),
                    &css_value(&style, "transition-duration"),
                    &css_value(&style, "transition-delay"),
                )
            });
        }
        self.anchor.borrow_mut().add()?;
        let shown = self.show_settled();
        if !self.is_open() {
            self.anchor.borrow_mut().remove();
        }
        shown
    }

    fn show_settled(&self) -> Result<bool, JsValue> {
        // The translated entrance frame would give the wrong gap and side.
        let animation = TemporaryStyle::suppress(&self.tip_style, "animation-name", "animation")?;
        self.tip
            .unchecked_ref::<PresentationElement>()
            .show_popover()?;
        if !self.is_open() {
            return Ok(false);
        }
        let trigger = self.trigger.unchecked_ref::<PresentationElement>().bounds();
        let tip = self.tip.unchecked_ref::<PresentationElement>().bounds();
        drop(animation);
        write_entrance_geometry(&self.tip_style, &trigger, &tip)?;
        Ok(true)
    }

    /// Hides the tip, keeping its anchor only for an actual painted native
    /// display exit. A cancelled exit settles the same way as a finished one.
    pub(crate) fn hide(&mut self) -> Result<(), JsValue> {
        if !self.is_open() {
            return Ok(());
        }
        self.exit = None;
        if self.has_discrete_exit && self.prefers_reduced_motion() {
            let transition =
                TemporaryStyle::suppress(&self.tip_style, "transition-property", "transition")?;
            self.tip
                .unchecked_ref::<PresentationElement>()
                .hide_popover()?;
            // Commit the hidden box before restoring the consumer's transition.
            if let Some(style) = self.computed_style() {
                let _ = style.get_property_value("display");
            }
            drop(transition);
            self.anchor.borrow_mut().remove();
            return Ok(());
        }
        self.tip
            .unchecked_ref::<PresentationElement>()
            .hide_popover()?;
        if !self.keep_anchor_for_exit() {
            self.anchor.borrow_mut().remove();
        }
        Ok(())
    }

    fn is_open(&self) -> bool {
        self.tip.matches(":popover-open").unwrap_or(false)
    }

    fn view(&self) -> Option<Window> {
        self.tip.owner_document()?.default_view()
    }

    fn computed_style(&self) -> Option<CssStyleDeclaration> {
        self.view()?.get_computed_style(&self.tip).ok().flatten()
    }

    fn prefers_reduced_motion(&self) -> bool {
        self.view()
            .and_then(|view| {
                view.match_media("(prefers-reduced-motion: reduce)")
                    .ok()
                    .flatten()
            })
            .is_some_and(|query| query.matches())
    }

    fn keep_anchor_for_exit(&mut self) -> bool {
        if !self.has_discrete_exit
            || !self
                .computed_style()
                .is_some_and(|style| css_value(&style, "display") != "none")
        {
            return false;
        }
        let Some(promise) = display_exit(self.tip.unchecked_ref()) else {
            return false;
        };
        // The promise has no strong DOM or controller references. Reopening or
        // dropping the presentation invalidates this exit even if it still runs.
        let exit = Rc::new(());
        let current = Rc::downgrade(&exit);
        let anchor = Rc::downgrade(&self.anchor);
        let finish = Closure::once_into_js(move || {
            if current.upgrade().is_some()
                && let Some(anchor) = anchor.upgrade()
            {
                anchor.borrow_mut().remove();
            }
        });
        if promise.on_settle(&finish, &finish).is_err() {
            return false;
        }
        self.exit = Some(exit);
        true
    }
}

impl Drop for TruncationPresentation {
    fn drop(&mut self) {
        self.exit = None;
        self.anchor.borrow_mut().remove();
        self.tip.remove();
    }
}

fn css_value(style: &CssStyleDeclaration, name: &str) -> String {
    style.get_property_value(name).unwrap_or_default()
}

fn property(value: &JsValue, name: &str) -> JsValue {
    Reflect::get(value, &JsValue::from_str(name)).unwrap_or(JsValue::UNDEFINED)
}

fn inline_style(element: &Element) -> Result<CssStyleDeclaration, JsValue> {
    let style = property(element.as_ref(), "style");
    if style.is_object() {
        // The native ElementCSSInlineStyle mixin covers HTML and SVG elements.
        Ok(style.unchecked_into())
    } else {
        Err(JsValue::from_str(
            "truncation anchor and tip need inline styles",
        ))
    }
}

fn display_exit(tip: &PresentationElement) -> Option<FinishedPromise> {
    tip.animations().ok()?.iter().find_map(|animation| {
        if property(&animation, "transitionProperty")
            .as_string()
            .as_deref()
            != Some("display")
            || property(&animation, "playState").as_string().as_deref() != Some("running")
        {
            return None;
        }
        let finished = property(&animation, "finished");
        finished.is_object().then(|| finished.unchecked_into())
    })
}

fn write_entrance_geometry(
    style: &CssStyleDeclaration,
    anchor: &ClientRect,
    tip: &ClientRect,
) -> Result<(), JsValue> {
    let (x, origin_x) = if tip.right() <= anchor.left() {
        ("1", "100%")
    } else if tip.left() >= anchor.right() {
        ("-1", "0%")
    } else {
        ("0", "50%")
    };
    let (y, origin_y) = if tip.bottom() <= anchor.top() {
        ("1", "100%")
    } else if tip.top() >= anchor.bottom() {
        ("-1", "0%")
    } else {
        ("0", "50%")
    };
    let gap = match (x, y) {
        ("1", _) => anchor.left() - tip.right(),
        ("-1", _) => tip.left() - anchor.right(),
        (_, "1") => anchor.top() - tip.bottom(),
        _ => tip.top() - anchor.bottom(),
    };
    style.set_property("--_astryx-layer-enter-x", x)?;
    style.set_property("--_astryx-layer-enter-y", y)?;
    style.set_property(
        "--_astryx-layer-enter-origin",
        &format!("{origin_x} {origin_y}"),
    )?;
    style.set_property("--_astryx-layer-enter-gap", &format!("{}px", gap.max(0.0)))
}

#[derive(PartialEq, Eq)]
struct Declaration {
    value: String,
    priority: String,
}

impl Declaration {
    fn read(style: &CssStyleDeclaration, name: &str) -> Self {
        Self {
            value: css_value(style, name),
            priority: style.get_property_priority(name),
        }
    }

    fn set(&self, style: &CssStyleDeclaration, name: &str) -> Result<(), JsValue> {
        if self.value.is_empty() {
            style.remove_property(name).map(|_| ())
        } else {
            style.set_property_with_priority(name, &self.value, &self.priority)
        }
    }
}

struct AnchorName {
    name: String,
    style: CssStyleDeclaration,
    owned: Option<(Declaration, Declaration)>,
}

impl AnchorName {
    fn new(trigger: &Element, tip_id: &str) -> Result<Self, JsValue> {
        let suffix: String = tip_id
            .encode_utf16()
            .map(|code| match u8::try_from(code) {
                Ok(byte) if byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-') => {
                    char::from(byte)
                }
                _ => '-',
            })
            .collect();
        Ok(Self {
            name: format!("--astryx-truncation-{suffix}"),
            style: inline_style(trigger)?,
            owned: None,
        })
    }

    fn add(&mut self) -> Result<(), JsValue> {
        let before = Declaration::read(&self.style, ANCHOR_NAME);
        let mut names: Vec<_> = anchor_names(&before.value).collect();
        if names.contains(&self.name.as_str()) {
            return Ok(());
        }
        names.push(&self.name);
        self.style
            .set_property_with_priority(ANCHOR_NAME, &names.join(", "), &before.priority)?;
        let installed = Declaration::read(&self.style, ANCHOR_NAME);
        if anchor_names(&installed.value).any(|name| name == self.name) {
            self.owned = Some((before, installed));
        }
        Ok(())
    }

    fn remove(&mut self) {
        let Some((before, installed)) = self.owned.take() else {
            return;
        };
        let current = Declaration::read(&self.style, ANCHOR_NAME);
        if current == installed {
            let _ = before.set(&self.style, ANCHOR_NAME);
        } else if anchor_names(&current.value).any(|name| name == self.name) {
            let remaining = Declaration {
                value: anchor_names(&current.value)
                    .filter(|name| *name != self.name)
                    .collect::<Vec<_>>()
                    .join(", "),
                priority: current.priority,
            };
            let _ = remaining.set(&self.style, ANCHOR_NAME);
        }
    }
}

fn anchor_names(value: &str) -> impl Iterator<Item = &str> {
    value
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty() && *name != "none")
}

struct TemporaryStyle<'a> {
    style: &'a CssStyleDeclaration,
    name: &'static str,
    before: Declaration,
    shorthand: &'static str,
    shorthand_before: Declaration,
    css_before: String,
    css_suppressed: String,
}

impl<'a> TemporaryStyle<'a> {
    fn suppress(
        style: &'a CssStyleDeclaration,
        name: &'static str,
        shorthand: &'static str,
    ) -> Result<Self, JsValue> {
        let before = Declaration::read(style, name);
        let shorthand_before = Declaration::read(style, shorthand);
        let css_before = style.css_text();
        style.set_property_with_priority(name, "none", IMPORTANT)?;
        Ok(Self {
            style,
            name,
            before,
            shorthand,
            shorthand_before,
            css_before,
            css_suppressed: style.css_text(),
        })
    }
}

impl Drop for TemporaryStyle<'_> {
    fn drop(&mut self) {
        if self.style.css_text() == self.css_suppressed {
            // Includes shorthand declarations with unresolved custom properties.
            self.style.set_css_text(&self.css_before);
            return;
        }
        let current = Declaration::read(self.style, self.name);
        if current.value != "none" || current.priority != IMPORTANT {
            return;
        }
        // Synchronous popover observers can edit inline styles. Do not roll back
        // the whole declaration block when only our suppression remains ours.
        if self.before.value.is_empty() && !self.shorthand_before.value.is_empty() {
            let _ = self.shorthand_before.set(self.style, self.shorthand);
        } else {
            let _ = self.before.set(self.style, self.name);
        }
    }
}
