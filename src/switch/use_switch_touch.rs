//! Private compositor owner for the pinned Switch touch presentation.

use std::cell::Cell;
use std::rc::Rc;

use wasm_bindgen::JsValue;
use web_sys::js_sys::parse_float;
use web_sys::{HtmlElement, HtmlInputElement};

use crate::motion::animator::browser::{CallOptions, EngineOptions, Motion, MotionEngine};
use crate::motion::animator::{PartialValues, PlayCurve, Property};
use crate::motion::presentation::{method, now};
use crate::motion::reduced_motion_plan::Reduction;
use crate::motion::resolve_motion::{resolve_motion, resolve_spring};
use crate::motion::role_value::browser::get;
use crate::motion::spring::absolute_velocity;
use crate::motion::theme_tempo::theme_tempo;
use crate::motion::uikit::switch::{register_switch_table, switch_control};

use super::switch_fill::read_fill_of;
use super::switch_touch::{
    SwitchTouchGeometry, ThumbSize, drag_target, settle_time, switch_touch_geometry,
};

const PRESENTATION: &str = "data-astryx-switch-motion";
const FADE_FILL: &str = "--_switch-fade-fill";

pub(super) struct SwitchTouch {
    input: HtmlInputElement,
    row: HtmlElement,
    track: HtmlElement,
    thumb: HtmlElement,
    thumb_motion: MotionEngine,
    fade: MotionEngine,
    shadow: MotionEngine,
    geometry: Cell<SwitchTouchGeometry>,
    direction: f64,
    is_on: Cell<bool>,
    is_visually_on: Cell<bool>,
    is_active: Cell<bool>,
    is_dragging: Cell<bool>,
    down_offset: Cell<f64>,
    last_translation: Cell<f64>,
    has_pending_travel: Cell<bool>,
    lift_time: Cell<Option<f64>>,
    settle_at: Cell<Option<f64>>,
    is_base_held: Cell<bool>,
    base_hold: Cell<u64>,
}

struct SettleTarget {
    property: Property,
    lifted: f64,
    rest: f64,
    factor: f64,
}

impl SwitchTouch {
    pub(super) fn attach(
        input: &HtmlInputElement,
        row: &HtmlElement,
        track: &HtmlElement,
        thumb: &HtmlElement,
    ) -> Result<Rc<Self>, JsValue> {
        register_switch_table().map_err(boundary_error)?;
        let geometry = measure_geometry(track, thumb)?;
        let direction = if computed(track, "direction")? == "rtl" {
            -1.0
        } else {
            1.0
        };
        let is_on = input.get_attribute("data-checked").as_deref() == Some("true");
        let thumb_motion = MotionEngine::new(Some(thumb), EngineOptions::default())?;
        let layer = |element| {
            MotionEngine::new(
                Some(element),
                EngineOptions {
                    pseudo: Some("::after".into()),
                    initial: values(Property::Opacity, 0.0),
                    base: values(Property::Opacity, 0.0),
                    ..EngineOptions::default()
                },
            )
        };
        let controller = Rc::new(Self {
            input: input.clone(),
            row: row.clone(),
            track: track.clone(),
            thumb: thumb.clone(),
            thumb_motion,
            fade: layer(track)?,
            shadow: layer(thumb)?,
            geometry: Cell::new(geometry),
            direction,
            is_on: Cell::new(is_on),
            is_visually_on: Cell::new(is_on),
            is_active: Cell::new(true),
            is_dragging: Cell::new(false),
            down_offset: Cell::new(0.0),
            last_translation: Cell::new(0.0),
            has_pending_travel: Cell::new(false),
            lift_time: Cell::new(None),
            settle_at: Cell::new(None),
            is_base_held: Cell::new(false),
            base_hold: Cell::new(0),
        });
        row.set_attribute(PRESENTATION, "touch")?;
        controller.paint_fade()?;
        Ok(controller)
    }

    fn now(&self) -> f64 {
        let view = self
            .track
            .owner_document()
            .and_then(|doc| doc.default_view());
        1000.0 * now(view.as_ref())
    }

    fn rest(&self, is_on: bool) -> f64 {
        if is_on {
            self.geometry.get().travel
        } else {
            0.0
        }
    }

    fn to_x(&self, offset: f64) -> f64 {
        self.direction * (offset - self.rest(self.is_on.get()))
    }

    pub(super) fn begin(self: &Rc<Self>) -> Result<(), JsValue> {
        self.land_base()?;
        self.geometry
            .set(measure_geometry(&self.track, &self.thumb)?);
        self.down_offset.set(
            self.rest(self.is_on.get())
                + self.direction * self.thumb_motion.sample(Property::X, None).0,
        );
        self.last_translation.set(0.0);
        self.has_pending_travel.set(false);
        self.is_dragging.set(true);
        if self.thumb_motion.reduced_motion() != Reduction::Off {
            return Ok(());
        }
        let time = self.now();
        self.lift_time.set(Some(time));
        let geometry = self.geometry.get();
        let mut targets = values(Property::ScaleX, geometry.lift_scale_x);
        targets[Property::ScaleY.index()] = Some(geometry.lift_scale_y);
        let weak = Rc::downgrade(self);
        self.thumb_motion.start(
            Motion::Animate {
                targets,
                velocities: [None; 6],
                spring: Some(role("lift")?),
            },
            CallOptions::default(),
            Box::new(move |start| {
                if let Some(owner) = weak.upgrade()
                    && owner.lift_time.get() == Some(time)
                {
                    owner.lift_time.set(Some(start * 1000.0));
                }
            }),
            Box::new(report_finished),
        )?;
        self.animate(&self.shadow, Property::Opacity, 1.0, "lift", None, false)
    }

    pub(super) fn track(&self, translation: f64, is_on: bool) -> Result<(), JsValue> {
        self.last_translation.set(translation);
        let target = self.to_x(drag_target(
            self.down_offset.get(),
            translation,
            &self.geometry.get(),
        ));
        if self.thumb_motion.reduced_motion() == Reduction::Off {
            self.animate(
                &self.thumb_motion,
                Property::X,
                target,
                "tracking",
                None,
                false,
            )?;
        } else {
            // Direct manipulation is not an autonomous reduced-motion cross-fade.
            self.thumb_motion.set(values(Property::X, target), false)?;
        }
        self.show_well(is_on, false)
    }

    pub(super) fn end(self: &Rc<Self>, target: bool) -> Result<(), JsValue> {
        self.is_dragging.set(false);
        self.has_pending_travel.set(false);
        if self.thumb_motion.reduced_motion() != Reduction::Off {
            if target == self.is_on.get() {
                // Returning an unchanged controlled value ends direct positioning immediately.
                self.thumb_motion.set(values(Property::X, 0.0), false)?;
            } else {
                // One dip, in the committed value's CSS frame, rather than one per callback.
                self.has_pending_travel.set(true);
            }
            self.show_well(target, true)?;
        } else {
            self.show_side(target, None, true)?;
        }
        self.settle(true)
    }

    pub(super) fn sync(self: &Rc<Self>, is_on: bool, visual: bool) -> Result<(), JsValue> {
        if is_on != self.is_on.get() {
            let previous = self.is_on.replace(is_on);
            let springs = self.thumb_motion.reduced_motion() == Reduction::Off;
            self.thumb_motion.rebase(
                values(
                    Property::X,
                    self.direction * (self.rest(previous) - self.rest(is_on)),
                ),
                if springs {
                    values(Property::X, 0.0)
                } else {
                    [None; 6]
                },
                None,
            )?;
            let before = self.geometry.get();
            let after = measure_geometry(&self.track, &self.thumb)?;
            self.geometry.set(after);
            if springs {
                self.rescale_thumb(before, after)?;
            }
            self.land_base()?;
            if self.is_visually_on.get() != is_on || !self.hold_base()? {
                self.swap_fade()?;
            }
            let was_dragging = self.is_dragging.replace(false);
            if was_dragging {
                self.settle(true)?;
            }
            let has_pending_travel = self.has_pending_travel.replace(false);
            if springs || was_dragging || has_pending_travel || self.is_visually_on.get() != is_on {
                let velocity = self.thumb_motion.sample(Property::X, None).1;
                self.show_side(is_on, Some(velocity), has_pending_travel)?;
            }
        } else if !self.is_dragging.get() && visual != self.is_visually_on.get() {
            self.has_pending_travel.set(false);
            self.show_side(visual, None, true)?;
        }
        Ok(())
    }

    pub(super) fn geometry_changed(&self) -> Result<(), JsValue> {
        self.geometry
            .set(measure_geometry(&self.track, &self.thumb)?);
        self.lift_time.set(None);
        self.settle_at.set(None);
        self.is_dragging.set(false);
        self.has_pending_travel.set(false);
        let mut rest = values(Property::X, 0.0);
        rest[Property::ScaleX.index()] = Some(1.0);
        rest[Property::ScaleY.index()] = Some(1.0);
        self.thumb_motion.set(rest, false)?;
        self.shadow.set(values(Property::Opacity, 0.0), false)
    }

    pub(super) fn reduction_changed(&self) -> Result<(), JsValue> {
        if self.thumb_motion.reduced_motion() == Reduction::Off {
            return Ok(());
        }
        self.lift_time.set(None);
        self.settle_at.set(None);
        let mut rest = values(Property::ScaleX, 1.0);
        rest[Property::ScaleY.index()] = Some(1.0);
        if self.is_dragging.get() {
            rest[Property::X.index()] = Some(self.to_x(drag_target(
                self.down_offset.get(),
                self.last_translation.get(),
                &self.geometry.get(),
            )));
        }
        self.thumb_motion.set(rest, false)?;
        self.shadow.set(values(Property::Opacity, 0.0), false)?;
        if !self.is_dragging.get() {
            self.show_side(self.is_visually_on.get(), None, false)?;
        }
        Ok(())
    }

    fn show_side(
        &self,
        is_on: bool,
        velocity: Option<f64>,
        is_touch_release: bool,
    ) -> Result<(), JsValue> {
        self.show_well(is_on, is_touch_release)?;
        self.animate(
            &self.thumb_motion,
            Property::X,
            self.to_x(self.rest(is_on)),
            "travel",
            velocity,
            is_touch_release,
        )
    }

    fn show_well(&self, is_on: bool, is_touch_release: bool) -> Result<(), JsValue> {
        if self.is_visually_on.get() != is_on {
            // A native click can reverse before the caller commits its next value.
            self.land_base()?;
            self.is_visually_on.set(is_on);
            self.paint_fade()?;
            self.animate_fade(None, is_touch_release)?;
        }
        Ok(())
    }

    fn animate_fade(&self, velocity: Option<f64>, is_touch_release: bool) -> Result<(), JsValue> {
        self.animate(
            &self.fade,
            Property::Opacity,
            if self.is_visually_on.get() == self.is_on.get() {
                0.0
            } else {
                1.0
            },
            if self.is_visually_on.get() {
                "wellOn"
            } else {
                "wellOff"
            },
            velocity,
            is_touch_release,
        )
    }

    fn paint_fade(&self) -> Result<(), JsValue> {
        let fill = read_fill_of(&self.input, &self.track, !self.is_on.get())?;
        self.track.style().set_property(FADE_FILL, &fill)
    }

    fn swap_fade(&self) -> Result<(), JsValue> {
        let (opacity, velocity) = self.fade.sample(Property::Opacity, None);
        self.paint_fade()?;
        self.fade.rebase(
            values(Property::Opacity, 1.0 - 2.0 * opacity),
            [None; 6],
            None,
        )?;
        self.animate_fade(Some(-velocity), false)
    }

    fn hold_base(self: &Rc<Self>) -> Result<bool, JsValue> {
        let fill = read_fill_of(&self.input, &self.track, !self.is_on.get())?;
        self.track.style().set_property("background-color", &fill)?;
        self.is_base_held.set(true);
        let generation = self.base_hold.get().wrapping_add(1);
        self.base_hold.set(generation);
        let weak = Rc::downgrade(self);
        let mut mask = [false; 6];
        mask[Property::Opacity.index()] = true;
        self.fade.at_rest(
            mask,
            Box::new(move || {
                if let Some(owner) = weak.upgrade()
                    && owner.is_active.get()
                    && owner.base_hold.get() == generation
                {
                    report(owner.land_base());
                }
            }),
        )?;
        Ok(true)
    }

    fn land_base(&self) -> Result<(), JsValue> {
        if !self.is_base_held.replace(false) {
            return Ok(());
        }
        self.base_hold.set(self.base_hold.get().wrapping_add(1));
        self.track.style().remove_property("background-color")?;
        self.swap_fade()
    }

    fn animate(
        &self,
        engine: &MotionEngine,
        property: Property,
        target: f64,
        spring: &str,
        velocity: Option<f64>,
        is_touch_release: bool,
    ) -> Result<(), JsValue> {
        let mut velocities = [None; 6];
        velocities[property.index()] = velocity;
        engine.start(
            Motion::Animate {
                targets: values(property, target),
                velocities,
                spring: Some(role(spring)?),
            },
            CallOptions {
                is_touch_release,
                ..CallOptions::default()
            },
            Box::new(|_| {}),
            Box::new(report_finished),
        )?;
        Ok(())
    }

    fn settle(&self, is_touch_release: bool) -> Result<(), JsValue> {
        let Some(lift_time) = self.lift_time.take() else {
            return Ok(());
        };
        let time = self.now();
        let group = switch_control().map_err(boundary_error)?;
        let style = self
            .thumb
            .owner_document()
            .and_then(|doc| doc.default_view())
            .and_then(|view| view.get_computed_style(&self.thumb).ok().flatten());
        let minimum = resolve_motion(group.as_ref(), Some("minimumLiftMs"), || {
            theme_tempo(style.as_ref())
        })?
        .as_f64()
        .ok_or_else(|| JsValue::from_str("Switch minimum lift must be milliseconds"))?;
        let settle_at = settle_time(time, lift_time, Some(minimum));
        self.settle_at.set(Some(settle_at));
        let hold = (settle_at - time) / 1000.0;
        let geometry = self.geometry.get();
        for (engine, property, lifted, rest) in [
            (
                &self.thumb_motion,
                Property::ScaleX,
                geometry.lift_scale_x,
                1.0,
            ),
            (
                &self.thumb_motion,
                Property::ScaleY,
                geometry.lift_scale_y,
                1.0,
            ),
            (&self.shadow, Property::Opacity, 1.0, 0.0),
        ] {
            self.play_settle(
                engine,
                SettleTarget {
                    property,
                    lifted,
                    rest,
                    factor: 1.0,
                },
                hold,
                is_touch_release,
            )?;
        }
        Ok(())
    }

    fn rescale_thumb(
        &self,
        before: SwitchTouchGeometry,
        after: SwitchTouchGeometry,
    ) -> Result<(), JsValue> {
        if before.thumb_width <= 0.0
            || before.thumb_height <= 0.0
            || after.thumb_width <= 0.0
            || after.thumb_height <= 0.0
        {
            return Ok(());
        }
        if before.thumb_width == after.thumb_width && before.thumb_height == after.thumb_height {
            return Ok(());
        }
        let is_held = self.lift_time.get().is_some();
        let hold = if is_held {
            0.0
        } else {
            self.settle_at
                .get()
                .map_or(0.0, |at| ((at - self.now()) / 1000.0).max(0.0))
        };
        for (property, factor, lifted) in [
            (
                Property::ScaleX,
                before.thumb_width / after.thumb_width,
                before.lift_scale_x,
            ),
            (
                Property::ScaleY,
                before.thumb_height / after.thumb_height,
                before.lift_scale_y,
            ),
        ] {
            let lifted = lifted * factor;
            self.play_settle(
                &self.thumb_motion,
                SettleTarget {
                    property,
                    lifted,
                    rest: if is_held { lifted } else { 1.0 },
                    factor,
                },
                hold,
                false,
            )?;
        }
        Ok(())
    }

    fn play_settle(
        &self,
        engine: &MotionEngine,
        target: SettleTarget,
        hold: f64,
        is_touch_release: bool,
    ) -> Result<(), JsValue> {
        let SettleTarget {
            property,
            lifted,
            rest,
            factor,
        } = target;
        let style = self
            .thumb
            .owner_document()
            .and_then(|doc| doc.default_view())
            .and_then(|view| view.get_computed_style(&self.thumb).ok().flatten());
        let lift = resolve_spring(&role("lift")?, || theme_tempo(style.as_ref()))
            .map_err(boundary_error)?;
        let settle = resolve_spring(&role("settle")?, || theme_tempo(style.as_ref()))
            .map_err(boundary_error)?;
        let (from, velocity) = engine.sample(property, None);
        // Scale/opacity rates are normalized coordinates; a box-size change
        // maps their velocity into the new unit interval just like their value.
        let velocity = absolute_velocity(velocity, 0.0, factor);
        let first = lift.solve(from * factor, lifted, velocity);
        let (held, held_velocity) = first.sample(hold);
        let second = settle.solve(held, rest, held_velocity);
        let duration = hold + second.settle_time(property.threshold());
        let curve = PlayCurve::new(
            duration,
            Rc::new(move |time| {
                if time < hold {
                    first.sample(time)
                } else {
                    second.sample(time - hold)
                }
            }),
        )
        .map_err(|_| JsValue::from_str("Switch settle curve has an invalid duration"))?;
        let mut curves: [Option<PlayCurve>; 6] = Default::default();
        curves[property.index()] = Some(curve);
        engine.start(
            Motion::Play {
                curves,
                is_decay: false,
            },
            CallOptions {
                is_touch_release,
                ..CallOptions::default()
            },
            Box::new(|_| {}),
            Box::new(report_finished),
        )?;
        Ok(())
    }
}

impl Drop for SwitchTouch {
    fn drop(&mut self) {
        self.is_active.set(false);
        self.base_hold.set(self.base_hold.get().wrapping_add(1));
        for engine in [&self.thumb_motion, &self.fade, &self.shadow] {
            report(engine.dispose(false));
        }
        for property in ["translate", "scale", "opacity"] {
            report(self.thumb.style().remove_property(property).map(|_| ()));
        }
        report(self.track.style().remove_property(FADE_FILL).map(|_| ()));
        if self.is_base_held.get() {
            report(
                self.track
                    .style()
                    .remove_property("background-color")
                    .map(|_| ()),
            );
        }
        report(self.row.remove_attribute(PRESENTATION));
    }
}

fn role(name: &str) -> Result<JsValue, JsValue> {
    get(switch_control().map_err(boundary_error)?.as_ref(), name)
}

fn values(property: Property, value: f64) -> PartialValues {
    let mut values = [None; 6];
    values[property.index()] = Some(value);
    values
}

fn measure_geometry(
    track: &HtmlElement,
    thumb: &HtmlElement,
) -> Result<SwitchTouchGeometry, JsValue> {
    let rect = method(track.as_ref(), "getBoundingClientRect")?.call0(track.as_ref())?;
    let dimension = |name| {
        get(&rect, name)?
            .as_f64()
            .ok_or_else(|| JsValue::from_str("Switch track box has no numeric dimension"))
    };
    let width = dimension("width")? - 2.0 * f64::from(track.client_left());
    let height = dimension("height")? - 2.0 * f64::from(track.client_top());
    if !(width > 0.0 && height > 0.0) {
        // Mounted events can precede the stylesheet or an ancestor's reveal. The
        // source controller starts with the size prop and measures again on use.
        let is_small = track
            .parent_element()
            .and_then(|control| control.get_attribute("data-size"))
            .as_deref()
            == Some("sm");
        let (width, height, diameter) = if is_small {
            (32.0, 20.0, 14.0)
        } else {
            (40.0, 24.0, 16.0)
        };
        return Ok(switch_touch_geometry(
            width,
            height,
            Some(ThumbSize {
                width: diameter,
                height: diameter,
            }),
        ));
    }
    let thumb_width = parse_float(&computed(thumb, "width")?);
    let thumb_height = parse_float(&computed(thumb, "height")?);
    let thumb = (thumb_width > 0.0 && thumb_height > 0.0).then_some(ThumbSize {
        width: thumb_width,
        height: thumb_height,
    });
    Ok(switch_touch_geometry(width, height, thumb))
}

fn computed(element: &HtmlElement, property: &str) -> Result<String, JsValue> {
    element
        .owner_document()
        .and_then(|doc| doc.default_view())
        .ok_or_else(|| JsValue::from_str("Switch motion requires its document window"))?
        .get_computed_style(element)?
        .ok_or_else(|| JsValue::from_str("Switch motion has no computed style"))?
        .get_property_value(property)
}

fn boundary_error(error: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&error.to_string())
}

fn report_finished(result: Result<bool, JsValue>) {
    report(result.map(|_| ()));
}

pub(super) fn report(result: Result<(), JsValue>) {
    if let Err(error) = result {
        web_sys::console::error_2(&JsValue::from_str("Switch touch motion failed"), &error);
    }
}
