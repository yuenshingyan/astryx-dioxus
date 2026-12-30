use wasm_bindgen::JsValue;
use web_sys::js_sys::parse_float;
use web_sys::{CssStyleDeclaration, Element, HtmlElement};

use super::LayoutEdge;
use super::geometry::{Axes, Point, box_scale, extent as pane_extent, rect, scroll};
use super::native::set;

pub(super) struct Inside {
    gutters: [String; 2],
    overflow: [String; 2],
    scroll: Point,
}

impl Inside {
    pub(super) fn read(
        pane: &HtmlElement,
        css: &CssStyleDeclaration,
        edge: LayoutEdge,
    ) -> Result<Self, JsValue> {
        let axis = edge.axis();
        Ok(Self {
            gutters: [
                css.get_property_value(&format!("padding-{axis}-start"))?,
                css.get_property_value(&format!("padding-{axis}-end"))?,
            ],
            overflow: [
                css.get_property_value("overflow-x")?,
                css.get_property_value("overflow-y")?,
            ],
            scroll: scroll(pane)?,
        })
    }

    pub(super) fn restore_scroll(&self, pane: &HtmlElement) -> Result<(), JsValue> {
        let current = scroll(pane)?;
        if current.x != self.scroll.x {
            set(pane.as_ref(), "scrollLeft", &self.scroll.x.into())?;
        }
        if current.y != self.scroll.y {
            set(pane.as_ref(), "scrollTop", &self.scroll.y.into())?;
        }
        Ok(())
    }
}

struct InlineProperty {
    name: String,
    value: String,
    priority: String,
    owned_value: Option<String>,
}

pub(super) struct ExtentHold {
    style: CssStyleDeclaration,
    saved: Vec<InlineProperty>,
}

pub(super) struct HeldSize {
    pub(super) extent: f64,
    pub(super) keep: f64,
}

impl ExtentHold {
    /// Force the old axis size back without taking its space back from the row.
    /// The first box beyond the moving edge must remain in its landed place.
    pub(super) fn new(
        pane: &HtmlElement,
        css: &CssStyleDeclaration,
        neighbour: Option<&Element>,
        axes: Axes,
        edge: LayoutEdge,
        HeldSize { extent, keep }: HeldSize,
        inside: &Inside,
    ) -> Result<Option<Self>, JsValue> {
        let axis = edge.axis();
        let margin = format!("margin-{}", edge.name());
        let css_size = if css.get_property_value("box-sizing")? == "border-box" {
            extent
        } else {
            let border_start = css.get_property_value(&format!("border-{axis}-start-width"))?;
            let border_end = css.get_property_value(&format!("border-{axis}-end-width"))?;
            let extras = [
                &inside.gutters[0],
                &inside.gutters[1],
                &border_start,
                &border_end,
            ]
            .into_iter()
            .map(|value| parse_float(value))
            .filter(|value| value.is_finite())
            .sum::<f64>();
            (extent - extras).max(0.0)
        };
        let size = format!("{css_size}px");
        let margin_at_rest = parse_float(&css.get_property_value(&margin)?);
        let margin_at_rest = if margin_at_rest.is_finite() {
            margin_at_rest
        } else {
            0.0
        };
        let freeing_margin = margin_at_rest + keep - extent;
        let before = neighbour
            .map(rect)
            .transpose()?
            .map(|bounds| axes.start(bounds));
        let properties = [
            (format!("{axis}-size"), size.clone()),
            (format!("min-{axis}-size"), size.clone()),
            (format!("max-{axis}-size"), size),
            ("flex-basis".into(), "auto".into()),
            ("flex-grow".into(), "0".into()),
            ("flex-shrink".into(), "0".into()),
            (format!("padding-{axis}-start"), inside.gutters[0].clone()),
            (format!("padding-{axis}-end"), inside.gutters[1].clone()),
            ("overflow-x".into(), inside.overflow[0].clone()),
            ("overflow-y".into(), inside.overflow[1].clone()),
            (margin.clone(), format!("{freeing_margin}px")),
        ];
        let style = pane.style();
        let saved = properties
            .iter()
            .filter(|(_, value)| !value.is_empty())
            .map(|(name, _)| {
                Ok(InlineProperty {
                    name: name.clone(),
                    value: style.get_property_value(name)?,
                    priority: style.get_property_priority(name),
                    owned_value: None,
                })
            })
            .collect::<Result<Vec<_>, JsValue>>()?;
        let mut hold = Self { style, saved };
        for (name, value) in properties.iter().filter(|(_, value)| !value.is_empty()) {
            hold.write(name, value)?;
        }
        let held_bounds = rect(pane)?;
        if (pane_extent(pane, axes, edge, held_bounds) - extent).abs() > 1.0 {
            hold.restore()?;
            return Ok(None);
        }
        if let (Some(neighbour), Some(before)) = (neighbour, before) {
            let drift = axes.towards(edge, axes.start(rect(neighbour)?) - before);
            if drift.abs() > 0.5 {
                let scale = axes.span(edge, box_scale(pane, held_bounds));
                hold.write(&margin, &format!("{}px", freeing_margin - drift / scale))?;
            }
            if !(axes.start(rect(neighbour)?) - before).is_small(1.0) {
                hold.restore()?;
                return Ok(None);
            }
        }
        inside.restore_scroll(pane)?;
        Ok(Some(hold))
    }

    fn write(&mut self, name: &str, value: &str) -> Result<(), JsValue> {
        self.style
            .set_property_with_priority(name, value, "important")?;
        if let Some(property) = self.saved.iter_mut().find(|property| property.name == name) {
            property.owned_value = Some(self.style.get_property_value(name)?);
        }
        Ok(())
    }

    pub(super) fn restore(&mut self) -> Result<(), JsValue> {
        let mut result = Ok(());
        for property in self.saved.drain(..).rev() {
            let restored = self
                .style
                .get_property_value(&property.name)
                .and_then(|current| {
                    // The caller may have committed a new declaration before this
                    // report sees that commit. Release only the declaration we own.
                    // Dioxus may rewrite a style declaration without its
                    // priority while preserving the leased value.
                    if property.owned_value.as_deref() != Some(current.as_str()) {
                        return Ok(());
                    }
                    if property.value.is_empty() {
                        self.style.remove_property(&property.name).map(|_| ())
                    } else {
                        self.style.set_property_with_priority(
                            &property.name,
                            &property.value,
                            &property.priority,
                        )
                    }
                });
            result = result.and(restored);
        }
        result
    }
}

impl Drop for ExtentHold {
    fn drop(&mut self) {
        let _ = self.restore();
    }
}
