//! Resizable's edge report from Meta Astryx `motion/animatedLayout.ts`.
//! Source pin: 476a3153417dbf75c565f7df05b0784e94ddd59e. See THIRD_PARTY_NOTICES.md.

use wasm_bindgen::JsValue;
use web_sys::{Element, HtmlElement, Window};

use crate::motion::spring::{SETTLING_EPSILON, Spring, SpringCurve, settling_duration};
use crate::motion::uikit::timing::{MOVE_CURVE, REDUCED_MOTION_CROSS_FADE_MS};
use crate::private_attributes::reduced_motion::theme_reduces_motion;

mod geometry;
mod hold;
mod native;

use self::geometry::{
    Axes, Candidate, Point, Rect, box_scale, candidates, extent, moved_by_app, neighbour, on_clock,
    origin, participates, rect, style, translate_scale, view_of, viewport, visible_rect,
};
use self::hold::{ExtentHold, HeldSize, Inside};
use self::native::{Kind, Motion, Paint, Samples, frame_time, start_time};

const MIN_SHIFT_PX: f64 = 0.5;

/// The logical edge facing the row content (the opposite edge is revealed first).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LayoutEdge {
    InlineStart,
    InlineEnd,
    BlockStart,
    BlockEnd,
}

impl LayoutEdge {
    fn name(self) -> &'static str {
        match self {
            Self::InlineStart => "inline-start",
            Self::InlineEnd => "inline-end",
            Self::BlockStart => "block-start",
            Self::BlockEnd => "block-end",
        }
    }

    fn axis(self) -> &'static str {
        match self {
            Self::InlineStart | Self::InlineEnd => "inline",
            Self::BlockStart | Self::BlockEnd => "block",
        }
    }

    fn is_end(self) -> bool {
        matches!(self, Self::InlineEnd | Self::BlockEnd)
    }
}

/// The release curve in milliseconds, over one unit of travel.
#[derive(Clone)]
pub(crate) struct GlideProgress {
    pub(crate) duration_ms: f64,
    curve: SpringCurve,
}

impl GlideProgress {
    /// The remaining share of a release glide, including spring overshoot.
    pub(crate) fn remaining(&self, elapsed_ms: f64) -> f64 {
        if elapsed_ms >= self.duration_ms {
            0.0
        } else {
            1.0 - self.curve.sample(elapsed_ms / 1000.0).0
        }
    }
}

/// Resolve an already tempo-adjusted spring at a velocity in move fractions/s.
pub(crate) fn spring_glide(
    spring: Spring,
    normalized_velocity: f64,
) -> Result<GlideProgress, JsValue> {
    if !normalized_velocity.is_finite()
        || [
            spring.mass,
            spring.stiffness,
            spring.damping,
            spring.stiffness / spring.mass,
        ]
        .into_iter()
        .any(|value| !value.is_finite() || value <= 0.0)
    {
        return Err(JsValue::from_str(
            "Resizable release needs a finite, damped spring and finite velocity",
        ));
    }
    let duration_ms = settling_duration(spring, normalized_velocity, SETTLING_EPSILON) * 1000.0;
    if !duration_ms.is_finite() || duration_ms <= 0.0 {
        return Err(JsValue::from_str(
            "Resizable release spring does not settle in a finite duration",
        ));
    }
    let curve = spring.solve(0.0, 1.0, normalized_velocity);
    Ok(GlideProgress { duration_ms, curve })
}

/// One pane's resize report. Reuse it across commits so landing or dropping it
/// also lands the row effects it owns; realm leases protect newer replacements.
pub(crate) struct EdgeReport {
    area: HtmlElement,
    pane: HtmlElement,
    edge: LayoutEdge,
    before: Option<Before>,
    motions: Vec<Motion>,
}

struct Before {
    frame: f64,
    pane_rect: Rect,
    box_extent: f64,
    shown: f64,
    inside: Inside,
    origin: Point,
    visible: Rect,
    neighbours: Vec<BeforeNeighbour>,
}

struct BeforeNeighbour {
    candidate: Candidate,
    held: Point,
}

struct Carry {
    motion: Motion,
    elapsed: f64,
    left: f64,
}

struct Shift {
    element: Element,
    raw: Point,
    held: Point,
    carry: Option<Carry>,
    scale: Point,
}

struct Translation {
    element: Element,
    scale: Point,
    samples: Samples,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Preference {
    Spatial,
    CoarseFade,
    Instant,
}

impl EdgeReport {
    /// Create an internal report for a pane and the row that bounds its walks.
    pub(crate) fn new(area: HtmlElement, pane: HtmlElement, edge: LayoutEdge) -> Self {
        Self {
            area,
            pane,
            edge,
            before: None,
            motions: Vec::new(),
        }
    }

    /// Capture the drawn extent and the row before the caller changes layout.
    pub(crate) fn measure_before(&mut self) -> Result<(), JsValue> {
        self.before = None;
        if !self.has_area() {
            return self.land();
        }
        let view = view_of(&self.pane)?;
        let frame = frame_time(&view)?;
        let css = style(&view, &self.pane)?;
        let axes = Axes::read(&css)?;
        let pane_rect = rect(&self.pane)?;
        let inside = Inside::read(&self.pane, &css, self.edge)?;
        let (shown, box_extent) = if let Some(running) = Motion::of(&self.pane, Kind::Pane) {
            let shown = running.offset(running.current_time()?)?.x;
            let size = running.box_extent()?;
            running.release()?;
            (shown, size)
        } else {
            let size = extent(&self.pane, axes, self.edge, pane_rect);
            (size, size)
        };
        let area_rect = rect(&self.area)?;
        let viewport = viewport(&view)?;
        let visible = visible_rect(area_rect, viewport);
        let origin = origin(&self.area, area_rect)?;
        let neighbours = candidates(&view, &self.pane, &self.area, visible, viewport, pane_rect)?
            .into_iter()
            .map(|mut candidate| {
                candidate.bounds =
                    on_clock(&view, &candidate.element, &self.area, candidate.bounds)?;
                let held = Motion::of(&candidate.element, Kind::Translate)
                    .map(|motion| motion.offset(motion.current_time()?))
                    .transpose()?
                    .unwrap_or_default();
                Ok(BeforeNeighbour { candidate, held })
            })
            .collect::<Result<Vec<_>, JsValue>>()?;
        self.before = Some(Before {
            frame,
            pane_rect,
            box_extent,
            shown,
            inside,
            origin,
            visible,
            neighbours,
        });
        Ok(())
    }

    /// Read the committed layout, and start its clip and sibling translations
    /// at one native document timeline time. Hit-test reports publish as a batch.
    pub(crate) fn animate(&mut self, progress: GlideProgress) -> Result<(), JsValue> {
        let Some(before) = self.before.take() else {
            return Ok(());
        };
        if !self.has_area() {
            return self.land();
        }
        let view = view_of(&self.pane)?;
        if frame_time(&view)? != before.frame {
            // A controlled owner that never committed the measured change must
            // not displace the row when a later commit arrives.
            return self.land();
        }
        let mut playing = Vec::new();
        if let Err(error) = self.play(&view, &before, &progress, &mut playing) {
            let _ = release_all(playing.into_iter().rev());
            let _ = self.land();
            return Err(error);
        }
        // A caught release can only scrub effects with its own start time.
        // Retargeted leases are already closed; land anything not retargeted.
        let previous = std::mem::replace(&mut self.motions, playing);
        release_all(previous.into_iter().rev())
    }

    /// Whether a native pane reveal, rather than caller sizing, owns its paint.
    pub(crate) fn is_gliding(&self) -> Result<bool, JsValue> {
        let Some(motion) = Motion::of(&self.pane, Kind::Pane) else {
            return Ok(false);
        };
        motion.has_extent_curve()
    }

    /// The extent actually shown, in pane-local pixels, including a paused clip.
    pub(crate) fn shown_extent(&self) -> Result<f64, JsValue> {
        if let Some(running) = Motion::of(&self.pane, Kind::Pane) {
            return Ok(running.offset(running.current_time()?)?.x);
        }
        // Between measure and animate the caller reads the committed extent
        // to normalize release velocity. The previous drawn extent is private
        // to the measurement, not a substitute for the live box here.
        let view = view_of(&self.pane)?;
        let axes = Axes::read(&style(&view, &self.pane)?)?;
        Ok(extent(&self.pane, axes, self.edge, rect(&self.pane)?))
    }

    /// Read the committed box, independent of a captured pre-commit extent.
    pub(crate) fn committed_extent(&self) -> Result<f64, JsValue> {
        let view = view_of(&self.pane)?;
        let axes = Axes::read(&style(&view, &self.pane)?)?;
        Ok(extent(&self.pane, axes, self.edge, rect(&self.pane)?))
    }

    /// Freeze the clip and all its row translations at the same native time.
    pub(crate) fn pause(&mut self) -> Result<(), JsValue> {
        let Some(clock) = self.clock() else {
            return Ok(());
        };
        let elapsed = clock.current_time()?;
        for motion in self.motions.iter().filter(|motion| motion.is_current()) {
            motion.pause(elapsed)?;
        }
        Ok(())
    }

    /// Scrub a caught (paused) reveal/conceal to the extent under the pointer.
    pub(crate) fn hold_at_extent(&mut self, wanted: f64) -> Result<(), JsValue> {
        if !wanted.is_finite() || wanted < 0.0 {
            return Err(JsValue::from_str(
                "Held pane extent must be finite and non-negative",
            ));
        }
        let Some(clock) = self.motions.iter().find(|motion| motion.is_current_pane()) else {
            return Ok(());
        };
        let Some(elapsed) = clock.time_for_extent(wanted)? else {
            return Ok(());
        };
        for motion in self.motions.iter().filter(|motion| motion.is_current()) {
            motion.seek(elapsed)?;
        }
        Ok(())
    }

    /// Resume a caught slide from its held native time on the document clock.
    pub(crate) fn resume(&mut self) -> Result<(), JsValue> {
        let Some(clock) = self.clock() else {
            return Ok(());
        };
        let start = frame_time(&view_of(&self.pane)?)? - clock.current_time()?;
        for motion in self.motions.iter().filter(|motion| motion.is_current()) {
            motion.resume(start)?;
        }
        Ok(())
    }

    /// Cancel owned effects and remove a conceal's temporary layout overrides.
    pub(crate) fn land(&mut self) -> Result<(), JsValue> {
        self.before = None;
        release_all(self.motions.drain(..).rev())
    }

    fn has_area(&self) -> bool {
        self.pane.is_connected() && self.area != self.pane && self.area.contains(Some(&self.pane))
    }

    fn clock(&self) -> Option<&Motion> {
        self.motions.iter().rev().find(|motion| motion.is_current())
    }

    fn play(
        &mut self,
        view: &Window,
        before: &Before,
        progress: &GlideProgress,
        playing: &mut Vec<Motion>,
    ) -> Result<(), JsValue> {
        before.inside.restore_scroll(&self.pane)?;
        let css = style(view, &self.pane)?;
        let axes = Axes::read(&css)?;
        let bounds = rect(&self.pane)?;
        let after = extent(&self.pane, axes, self.edge, bounds);
        let area_bounds = rect(&self.area)?;
        let visible = visible_rect(area_bounds, viewport(view)?);
        let is_visible = bounds.intersects(visible) || before.pane_rect.intersects(before.visible);
        let should_clip = is_visible && (after - before.shown).abs() >= MIN_SHIFT_PX;
        let is_conceal = after < before.shown;
        let preference = preference(view, &self.area)?;
        if preference != Preference::Spatial {
            self.land()?;
            release_all(
                before
                    .neighbours
                    .iter()
                    .filter_map(|entry| Motion::of(&entry.candidate.element, Kind::Translate)),
            )?;
            if preference == Preference::CoarseFade && should_clip && !is_conceal {
                let duration = REDUCED_MOTION_CROSS_FADE_MS.min(200.0);
                let [x1, y1, x2, y2] = MOVE_CURVE;
                let easing = format!("cubic-bezier({x1}, {y1}, {x2}, {y2})");
                let samples = Samples::new(duration, |_| Point { x: after, y: 0.0 })?;
                playing.push(Motion::play(
                    view,
                    &self.pane,
                    start_time(view)?,
                    samples,
                    Paint::Fade {
                        extent: after,
                        easing,
                    },
                )?);
            }
            return Ok(());
        }
        if !progress.duration_ms.is_finite() || progress.duration_ms <= 0.0 {
            return Err(JsValue::from_str(
                "Resizable release glide needs a finite positive duration",
            ));
        }
        let carries = take_carries(&before.neighbours)?;
        let following = neighbour(view, &self.pane, &self.area, self.edge)?;
        let extent = if is_conceal {
            before.box_extent.max(before.shown)
        } else {
            after
        };
        let hold = if should_clip && is_conceal {
            ExtentHold::new(
                &self.pane,
                &css,
                following.as_ref(),
                axes,
                self.edge,
                HeldSize {
                    extent,
                    keep: after,
                },
                &before.inside,
            )?
        } else {
            None
        };
        let shifts = self.shifts(
            view,
            before,
            carries,
            visible,
            origin(&self.area, area_bounds)?,
        )?;
        let duration = shifts
            .iter()
            .filter_map(|shift| shift.carry.as_ref().map(|carry| carry.left))
            .fold(progress.duration_ms, f64::max);
        let translations = translations(&self.area, &shifts, progress, duration)?;
        let clip = if should_clip && (!is_conceal || hold.is_some()) {
            let pane_scale = axes.span(self.edge, box_scale(&self.pane, rect(&self.pane)?));
            let rider = EdgeRide::new(self, &translations, following.as_ref(), axes, pane_scale);
            let from = before.shown - after;
            // A gap or an interrupted clip can start with a different extent
            // from the row's offset. Keep the drawn extent as the first frame.
            let correction = from - rider.as_ref().map_or(0.0, |ride| ride.at(0.0));
            let samples = Samples::new(duration, |time| {
                let offset = rider.as_ref().map_or(0.0, |ride| ride.at(time));
                let shown = after + offset + correction * progress.remaining(time);
                Point {
                    x: shown.clamp(0.0, extent),
                    y: 0.0,
                }
            })?;
            Some((
                samples,
                Paint::Clip {
                    axes,
                    edge: self.edge,
                    extent,
                    hold,
                },
            ))
        } else {
            None
        };

        // No DOM layout is measured after the first effect has started.
        let start = start_time(view)?;
        for Translation {
            element,
            scale,
            samples,
        } in translations
        {
            playing.push(Motion::play(
                view,
                &element,
                start,
                samples,
                Paint::Translate { scale },
            )?);
        }
        if let Some((samples, paint)) = clip {
            playing.push(Motion::play(view, &self.pane, start, samples, paint)?);
        }
        Ok(())
    }

    fn shifts(
        &self,
        view: &Window,
        before: &Before,
        carries: Vec<Option<Carry>>,
        visible: Rect,
        origin: Point,
    ) -> Result<Vec<Shift>, JsValue> {
        let mut shifts = Vec::new();
        for (entry, carry) in before.neighbours.iter().zip(carries) {
            let Candidate {
                element,
                bounds,
                is_before,
            } = &entry.candidate;
            if !element.is_connected() || !self.area.contains(Some(element)) {
                continue;
            }
            let after = rect(element)?;
            if !participates(view, element, after)?
                || !(bounds.intersects(before.visible) || after.intersects(visible))
                || moved_by_app(view, element)?
            {
                continue;
            }
            let after = on_clock(view, element, &self.area, after)?;
            let container = element.parent_element().unwrap_or_else(|| element.clone());
            let axes = Axes::read(&style(view, &container)?)?;
            let mut raw = axes.start(*bounds) - axes.start(after);
            if *is_before {
                let scroll = origin - before.origin;
                let nearer = |value: f64, shift: f64| {
                    if (value + shift).abs() < value.abs() {
                        value + shift
                    } else {
                        value
                    }
                };
                raw = Point {
                    x: nearer(raw.x, scroll.x),
                    y: nearer(raw.y, scroll.y),
                };
            }
            let scale = translate_scale(view, element, after)?;
            shifts.push(Shift {
                element: element.clone(),
                raw,
                held: entry.held,
                carry,
                scale,
            });
        }
        Ok(shifts)
    }
}

impl Drop for EdgeReport {
    fn drop(&mut self) {
        let _ = self.land();
    }
}

fn preference(view: &Window, area: &Element) -> Result<Preference, JsValue> {
    let matches = |query| {
        view.match_media(query)
            .map(|media| media.is_some_and(|media| media.matches()))
    };
    if theme_reduces_motion(Some(area)) || matches("(prefers-reduced-motion: reduce)")? {
        Ok(if matches("(pointer: coarse)")? {
            Preference::CoarseFade
        } else {
            Preference::Instant
        })
    } else {
        Ok(Preference::Spatial)
    }
}

fn release_all(motions: impl IntoIterator<Item = Motion>) -> Result<(), JsValue> {
    let mut first_error = None;
    // Release every lease even when an earlier DOM cleanup failed.
    for motion in motions {
        if let Err(error) = motion.release()
            && first_error.is_none()
        {
            first_error = Some(error);
        }
    }
    first_error.map_or(Ok(()), Err)
}

fn take_carries(neighbours: &[BeforeNeighbour]) -> Result<Vec<Option<Carry>>, JsValue> {
    neighbours
        .iter()
        .map(|entry| {
            let Some(motion) = Motion::of(&entry.candidate.element, Kind::Translate) else {
                return Ok(None);
            };
            let elapsed = motion.current_time()?;
            let left = motion.duration()? - elapsed;
            motion.release()?;
            Ok((left > 0.0).then_some(Carry {
                motion,
                elapsed,
                left,
            }))
        })
        .collect()
}

fn translations(
    area: &Element,
    shifts: &[Shift],
    progress: &GlideProgress,
    duration: f64,
) -> Result<Vec<Translation>, JsValue> {
    // Ancestors in the walk carry their children. Remove the nearest such
    // ancestor's total displacement, not each ancestor's total displacement.
    let mut translations = Vec::new();
    for shift in shifts.iter().rev() {
        let mut raw = shift.raw;
        let mut ancestor = shift.element.parent_element();
        while let Some(node) = ancestor.filter(|node| node != area) {
            if let Some(parent) = shifts.iter().find(|parent| parent.element == node) {
                raw = raw - parent.raw;
                break;
            }
            ancestor = node.parent_element();
        }
        if raw.is_small(MIN_SHIFT_PX) && shift.carry.is_none() {
            continue;
        }
        let added = raw.unscaled(shift.scale) - shift.held;
        let samples = Samples::try_new(duration, |time| {
            let carried = shift
                .carry
                .as_ref()
                .map(|carry| carry.motion.offset(carry.elapsed + time))
                .transpose()?
                .unwrap_or_default();
            Ok(carried + added.times(progress.remaining(time)))
        })?;
        translations.push(Translation {
            element: shift.element.clone(),
            scale: shift.scale,
            samples,
        });
    }
    Ok(translations)
}

struct EdgeRide<'a> {
    carriers: Vec<(&'a Translation, f64)>,
    axes: Axes,
    edge: LayoutEdge,
    pane_scale: f64,
}

impl<'a> EdgeRide<'a> {
    fn new(
        report: &EdgeReport,
        translations: &'a [Translation],
        neighbour: Option<&Element>,
        axes: Axes,
        pane_scale: f64,
    ) -> Option<Self> {
        let neighbour = neighbour?;
        let carriers = translations
            .iter()
            .filter_map(|translation| {
                let carries_neighbour = translation.element.contains(Some(neighbour));
                let carries_pane = translation.element.contains(Some(&report.pane));
                match (carries_neighbour, carries_pane) {
                    (true, false) => Some((translation, 1.0)),
                    (false, true) => Some((translation, -1.0)),
                    _ => None,
                }
            })
            .collect::<Vec<_>>();
        (!carriers.is_empty()).then_some(Self {
            carriers,
            axes,
            edge: report.edge,
            pane_scale,
        })
    }

    fn at(&self, time: f64) -> f64 {
        let offset = self
            .carriers
            .iter()
            .fold(Point::default(), |sum, (translation, sign)| {
                sum + translation
                    .samples
                    .at(time)
                    .scaled(translation.scale)
                    .times(*sign)
            });
        self.axes.towards(self.edge, offset) / self.pane_scale
    }
}
