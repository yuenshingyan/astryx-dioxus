use std::ops::{Add, Sub};

use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Reflect, parse_float};
use web_sys::{CssStyleDeclaration, Element, HtmlElement, Window};

use crate::motion::presentation::method;

use super::LayoutEdge;
use super::native::{Kind, Motion, get};

#[derive(Clone, Copy, Default)]
pub(super) struct Point {
    pub(super) x: f64,
    pub(super) y: f64,
}

impl Point {
    pub(super) fn times(self, factor: f64) -> Self {
        Self {
            x: self.x * factor,
            y: self.y * factor,
        }
    }

    pub(super) fn scaled(self, scale: Self) -> Self {
        Self {
            x: self.x * scale.x,
            y: self.y * scale.y,
        }
    }

    pub(super) fn unscaled(self, scale: Self) -> Self {
        Self {
            x: self.x / scale.x,
            y: self.y / scale.y,
        }
    }

    pub(super) fn is_small(self, threshold: f64) -> bool {
        self.x.abs() < threshold && self.y.abs() < threshold
    }
}

impl Add for Point {
    type Output = Self;

    fn add(self, other: Self) -> Self {
        Self {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

impl Sub for Point {
    type Output = Self;

    fn sub(self, other: Self) -> Self {
        Self {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Rect {
    pub(super) origin: Point,
    size: Point,
}

impl Rect {
    pub(super) fn intersects(self, other: Self) -> bool {
        self.has_box()
            && other.has_box()
            && self.origin.x < other.origin.x + other.size.x
            && other.origin.x < self.origin.x + self.size.x
            && self.origin.y < other.origin.y + other.size.y
            && other.origin.y < self.origin.y + self.size.y
    }

    fn has_box(self) -> bool {
        self.size.x > 0.0 && self.size.y > 0.0
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Top,
    Right,
    Bottom,
    Left,
}

#[derive(Clone, Copy)]
pub(super) struct Axes {
    inline_start: Side,
    block_start: Side,
}

impl Axes {
    pub(super) fn read(style: &CssStyleDeclaration) -> Result<Self, JsValue> {
        let is_rtl = style.get_property_value("direction")? == "rtl";
        let (inline_start, block_start) = match style.get_property_value("writing-mode")?.as_str() {
            "vertical-rl" | "sideways-rl" => (Side::Top, Side::Right),
            "vertical-lr" => (Side::Top, Side::Left),
            "sideways-lr" => (Side::Bottom, Side::Left),
            _ => (Side::Left, Side::Top),
        };
        Ok(Self {
            inline_start: if is_rtl {
                inline_start.opposite()
            } else {
                inline_start
            },
            block_start,
        })
    }

    fn side(self, edge: LayoutEdge) -> Side {
        match edge {
            LayoutEdge::InlineStart => self.inline_start,
            LayoutEdge::InlineEnd => self.inline_start.opposite(),
            LayoutEdge::BlockStart => self.block_start,
            LayoutEdge::BlockEnd => self.block_start.opposite(),
        }
    }

    pub(super) fn span(self, edge: LayoutEdge, size: Point) -> f64 {
        self.side(edge).component(size)
    }

    pub(super) fn towards(self, edge: LayoutEdge, offset: Point) -> f64 {
        match self.side(edge) {
            Side::Top => -offset.y,
            Side::Right => offset.x,
            Side::Bottom => offset.y,
            Side::Left => -offset.x,
        }
    }

    pub(super) fn clip(self, edge: LayoutEdge, hidden: f64) -> String {
        match self.side(edge) {
            Side::Top => format!("inset({hidden}px 0px 0px 0px)"),
            Side::Right => format!("inset(0px {hidden}px 0px 0px)"),
            Side::Bottom => format!("inset(0px 0px {hidden}px 0px)"),
            Side::Left => format!("inset(0px 0px 0px {hidden}px)"),
        }
    }

    pub(super) fn start(self, rect: Rect) -> Point {
        let starts = [self.inline_start, self.block_start];
        Point {
            x: rect.origin.x
                + if starts.contains(&Side::Right) {
                    rect.size.x
                } else {
                    0.0
                },
            y: rect.origin.y
                + if starts.contains(&Side::Bottom) {
                    rect.size.y
                } else {
                    0.0
                },
        }
    }
}

impl Side {
    fn opposite(self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Right => Self::Left,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
        }
    }

    fn component(self, size: Point) -> f64 {
        match self {
            Self::Left | Self::Right => size.x,
            Self::Top | Self::Bottom => size.y,
        }
    }
}

pub(super) fn number(value: &JsValue, property: &str) -> Result<f64, JsValue> {
    Reflect::get(value, &property.into())?
        .as_f64()
        .filter(|number| number.is_finite())
        .ok_or_else(|| JsValue::from_str(&format!("Animated layout needs a finite {property}")))
}

pub(super) fn rect(element: &Element) -> Result<Rect, JsValue> {
    let bounds = method(element.as_ref(), "getBoundingClientRect")?.call0(element.as_ref())?;
    Ok(Rect {
        origin: Point {
            x: number(&bounds, "left")?,
            y: number(&bounds, "top")?,
        },
        size: Point {
            x: number(&bounds, "width")?,
            y: number(&bounds, "height")?,
        },
    })
}

pub(super) fn view_of(element: &Element) -> Result<Window, JsValue> {
    element
        .owner_document()
        .and_then(|doc| doc.default_view())
        .ok_or_else(|| {
            JsValue::from_str("Animated layout requires an element in a document with a window")
        })
}

pub(super) fn style(view: &Window, element: &Element) -> Result<CssStyleDeclaration, JsValue> {
    view.get_computed_style(element)?.ok_or_else(|| {
        JsValue::from_str("Animated layout could not read the element's computed style")
    })
}

pub(super) fn viewport(view: &Window) -> Result<Point, JsValue> {
    Ok(Point {
        x: number(view.as_ref(), "innerWidth")?,
        y: number(view.as_ref(), "innerHeight")?,
    })
}

pub(super) fn visible_rect(area: Rect, viewport: Point) -> Rect {
    let x = area.origin.x.max(0.0);
    let y = area.origin.y.max(0.0);
    Rect {
        origin: Point { x, y },
        size: Point {
            x: ((area.origin.x + area.size.x).min(viewport.x) - x).max(0.0),
            y: ((area.origin.y + area.size.y).min(viewport.y) - y).max(0.0),
        },
    }
}

pub(super) fn scroll(element: &Element) -> Result<Point, JsValue> {
    Ok(Point {
        x: number(element.as_ref(), "scrollLeft")?,
        y: number(element.as_ref(), "scrollTop")?,
    })
}

pub(super) fn origin(area: &HtmlElement, bounds: Rect) -> Result<Point, JsValue> {
    Ok(bounds.origin - scroll(area)?.scaled(box_scale(area, bounds)))
}

fn rounded_scale(drawn: f64, layout: f64) -> f64 {
    if drawn <= 0.0 || layout <= 0.0 {
        return 1.0;
    }
    let scale = drawn / layout;
    if (scale - 1.0).abs() < 0.01 {
        1.0
    } else {
        scale
    }
}

pub(super) fn box_scale(element: &HtmlElement, bounds: Rect) -> Point {
    Point {
        x: rounded_scale(bounds.size.x, f64::from(element.offset_width())),
        y: rounded_scale(bounds.size.y, f64::from(element.offset_height())),
    }
}

pub(super) fn extent(pane: &HtmlElement, axes: Axes, edge: LayoutEdge, bounds: Rect) -> f64 {
    axes.span(edge, bounds.size.unscaled(box_scale(pane, bounds)))
}

fn transform_values(value: &str) -> Vec<f64> {
    if value == "none" {
        return Vec::new();
    }
    value
        .split(|ch: char| ch == ',' || ch.is_ascii_whitespace())
        .filter(|part| !part.is_empty())
        .map(parse_float)
        .collect()
}

pub(super) fn translate_scale(
    view: &Window,
    element: &Element,
    bounds: Rect,
) -> Result<Point, JsValue> {
    let Some(html) = element.dyn_ref::<HtmlElement>() else {
        // SVG and other non-HTML boxes have no offset sizes; the containing
        // HTML box supplies the enclosing scale instead.
        let mut parent = element.parent_element();
        while let Some(node) = parent {
            if let Some(html) = node.dyn_ref::<HtmlElement>() {
                let bounds = rect(&node)?;
                if bounds.has_box() {
                    return Ok(box_scale(html, bounds));
                }
            }
            parent = node.parent_element();
        }
        return Ok(Point { x: 1.0, y: 1.0 });
    };
    let computed = style(view, element)?;
    let mut scale = box_scale(html, bounds);
    let own = computed.get_property_value("scale")?;
    let mut parts = own
        .split_whitespace()
        .filter(|part| *part != "none")
        .map(|part| {
            if let Some(percent) = part.strip_suffix('%') {
                parse_float(percent) / 100.0
            } else {
                parse_float(part)
            }
        });
    let own_x = parts.next().unwrap_or(1.0).abs();
    let own_y = parts.next().unwrap_or(own_x).abs();
    let matrix = computed.get_property_value("transform")?;
    let matrix_scale = matrix
        .split_once('(')
        .and_then(|(_, args)| args.strip_suffix(')'))
        .map(transform_values);
    let (matrix_x, matrix_y) = match matrix_scale.as_deref() {
        Some([a, b, c, d, _, _]) => (a.hypot(*b), c.hypot(*d)),
        Some([a, b, c, _, e, f, g, _, ..]) => (a.hypot(*b).hypot(*c), e.hypot(*f).hypot(*g)),
        _ => (1.0, 1.0),
    };
    let remove_own = |value, own: f64| {
        if own.is_finite() && own > 0.0 {
            value / own
        } else {
            value
        }
    };
    scale.x = remove_own(scale.x, own_x * matrix_x);
    scale.y = remove_own(scale.y, own_y * matrix_y);
    Ok(scale)
}

#[derive(PartialEq, Eq)]
enum Part {
    Box,
    Contents,
    Skipped,
}

fn part(view: &Window, element: &Element) -> Result<Part, JsValue> {
    let style = style(view, element)?;
    let display = style.get_property_value("display")?;
    if display == "contents" {
        return Ok(Part::Contents);
    }
    let position = style.get_property_value("position")?;
    let visibility = style.get_property_value("visibility")?;
    // Check separately: an engine may recognize only one top-layer selector.
    let is_top_layer = [":popover-open", ":modal", ":fullscreen"]
        .into_iter()
        .any(|selector| element.matches(selector).unwrap_or(false));
    Ok(
        if display == "none"
            || matches!(visibility.as_str(), "hidden" | "collapse")
            || matches!(position.as_str(), "absolute" | "fixed")
            || is_top_layer
        {
            Part::Skipped
        } else {
            Part::Box
        },
    )
}

pub(super) fn participates(
    view: &Window,
    element: &Element,
    bounds: Rect,
) -> Result<bool, JsValue> {
    Ok(bounds.has_box() && part(view, element)? == Part::Box)
}

fn sibling(element: &Element, is_after: bool) -> Option<Element> {
    if is_after {
        element.next_element_sibling()
    } else {
        element.previous_element_sibling()
    }
}

fn child(element: &Element, is_after: bool) -> Option<Element> {
    if is_after {
        element.first_element_child()
    } else {
        element.last_element_child()
    }
}

fn walk(
    view: &Window,
    start: Option<Element>,
    is_after: bool,
    visit: &mut impl FnMut(Element, Rect) -> bool,
) -> Result<bool, JsValue> {
    let mut current = start;
    while let Some(element) = current {
        current = sibling(&element, is_after);
        match part(view, &element)? {
            Part::Box => {
                let bounds = rect(&element)?;
                if bounds.has_box() && !visit(element, bounds) {
                    return Ok(false);
                }
            }
            Part::Contents => {
                if !walk(view, child(&element, is_after), is_after, visit)? {
                    return Ok(false);
                }
            }
            Part::Skipped => {}
        }
    }
    Ok(true)
}

pub(super) fn neighbour(
    view: &Window,
    pane: &Element,
    area: &Element,
    edge: LayoutEdge,
) -> Result<Option<Element>, JsValue> {
    let mut node = Some(pane.clone());
    while let Some(element) = node.filter(|node| node != area) {
        let mut found = None;
        let is_after = edge.is_end();
        walk(
            view,
            sibling(&element, is_after),
            is_after,
            &mut |candidate, _| {
                found = Some(candidate);
                false
            },
        )?;
        if found.is_some() {
            return Ok(found);
        }
        node = element.parent_element();
    }
    Ok(None)
}

pub(super) struct Candidate {
    pub(super) element: Element,
    pub(super) bounds: Rect,
    pub(super) is_before: bool,
}

pub(super) fn candidates(
    view: &Window,
    pane: &Element,
    area: &Element,
    visible: Rect,
    viewport: Point,
    pane_bounds: Rect,
) -> Result<Vec<Candidate>, JsValue> {
    let mut found = Vec::new();
    let mut node = Some(pane.clone());
    let reach = viewport.y.max(pane_bounds.size.y);
    let band_top = visible.origin.y - reach;
    let band_bottom = visible.origin.y + visible.size.y + reach;
    while let Some(element) = node.filter(|element| element != area) {
        let parent = element.parent_element();
        let parent_style = parent
            .as_ref()
            .map(|parent| style(view, parent))
            .transpose()?;
        let mut is_ordered_block = false;
        let mut walks_to_band = false;
        if let Some(style) = parent_style {
            let display = style.get_property_value("display")?;
            let columns = style.get_property_value("column-count")?;
            let width = style.get_property_value("column-width")?;
            is_ordered_block = matches!(display.as_str(), "block" | "flow-root")
                && style.get_property_value("writing-mode")? == "horizontal-tb"
                && matches!(columns.as_str(), "" | "auto")
                && matches!(width.as_str(), "" | "auto");
            walks_to_band = style.get_property_value("overflow-anchor")? == "none";
        }
        for is_after in [true, false] {
            walk(
                view,
                sibling(&element, is_after),
                is_after,
                &mut |element, bounds| {
                    if is_ordered_block && bounds.origin.y > band_bottom {
                        return !is_after;
                    }
                    if is_ordered_block && bounds.origin.y + bounds.size.y < band_top {
                        return is_after && walks_to_band;
                    }
                    found.push(Candidate {
                        element,
                        bounds,
                        is_before: !is_after,
                    });
                    true
                },
            )?;
        }
        if element != *pane {
            let bounds = rect(&element)?;
            if participates(view, &element, bounds)? {
                found.push(Candidate {
                    element,
                    bounds,
                    is_before: true,
                });
            }
        }
        node = parent;
    }
    Ok(found)
}

/// Remove the engine's live translate sampling from the rect and put each
/// carrier back on its Animation.currentTime (not the time of the DOM read).
pub(super) fn on_clock(
    view: &Window,
    element: &Element,
    area: &Element,
    mut bounds: Rect,
) -> Result<Rect, JsValue> {
    let mut carriers = Vec::new();
    let mut node = Some(element.clone());
    while let Some(element) = node.filter(|element| element != area) {
        if let Some(motion) = Motion::of(&element, Kind::Translate) {
            let offset = motion.offset(motion.current_time()?)?;
            carriers.push((element.clone(), offset));
        }
        node = element.parent_element();
    }
    if carriers.is_empty() {
        return Ok(bounds);
    }
    let read_applied = || {
        carriers
            .iter()
            .map(|(node, _)| style(view, node)?.get_property_value("translate"))
            .collect::<Result<Vec<_>, _>>()
    };
    let mut applied = read_applied()?;
    bounds = rect(element)?;
    for _ in 0..3 {
        let next = read_applied()?;
        if next == applied {
            break;
        }
        applied = next;
        bounds = rect(element)?;
    }
    for ((node, sampled), applied) in carriers.iter().zip(applied) {
        let applied = transform_values(&applied);
        let px = |index: usize| {
            applied
                .get(index)
                .copied()
                .filter(|value| value.is_finite())
                .unwrap_or(0.0)
        };
        let shift = *sampled - Point { x: px(0), y: px(1) };
        let scale = translate_scale(
            view,
            node,
            if *node == *element {
                bounds
            } else {
                rect(node)?
            },
        )?;
        bounds.origin = bounds.origin + shift.scaled(scale);
    }
    Ok(bounds)
}

fn stays_in_place(property: &str, value: &str) -> bool {
    if matches!(value, "" | "none") || property == "scale" {
        return true;
    }
    let all_zero = |values: &[f64]| !values.is_empty() && values.iter().all(|value| *value == 0.0);
    match property {
        "translate" => all_zero(&transform_values(value)),
        "rotate" => transform_values(value).last() == Some(&0.0),
        _ => {
            value.trim_end().ends_with(')')
                && value.split_terminator(')').all(|part| {
                    let Some((name, args)) = part.trim().split_once('(') else {
                        return false;
                    };
                    let numbers = transform_values(args);
                    match name {
                        "matrix" => matches!(numbers.as_slice(), [_, 0.0, 0.0, _, 0.0, 0.0]),
                        "matrix3d" => {
                            numbers.len() == 16
                                && numbers
                                    .iter()
                                    .enumerate()
                                    .all(|(index, value)| index % 5 == 0 || *value == 0.0)
                        }
                        "rotate3d" => numbers.get(3) == Some(&0.0),
                        name if name.starts_with("scale") => true,
                        name if name.starts_with("translate")
                            || name.starts_with("rotate")
                            || name.starts_with("skew") =>
                        {
                            all_zero(&numbers)
                        }
                        _ => false,
                    }
                })
        }
    }
}

pub(super) fn moved_by_app(view: &Window, element: &Element) -> Result<bool, JsValue> {
    const PROPERTIES: [&str; 3] = ["translate", "rotate", "transform"];
    let style = style(view, element)?;
    for property in PROPERTIES {
        if !stays_in_place(property, &style.get_property_value(property)?) {
            return Ok(true);
        }
    }
    let animations = method(element.as_ref(), "getAnimations")?.call0(element.as_ref())?;
    for animation in Array::from(&animations).iter() {
        let effect = get(&animation, "effect")?;
        if let Ok(keyframes) = method(&effect, "getKeyframes") {
            for frame in Array::from(&keyframes.call0(&effect)?).iter() {
                for property in PROPERTIES {
                    if let Some(value) = get(&frame, property)?.as_string()
                        && !stays_in_place(property, &value)
                    {
                        return Ok(true);
                    }
                }
            }
        }
    }
    Ok(false)
}
