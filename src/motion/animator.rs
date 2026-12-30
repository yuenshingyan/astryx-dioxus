//! Time-parametric segments shared by animation handles, synchronous reads and compositor bakes.

use std::rc::Rc;

use super::bezier::cubic_bezier;
use super::spring::Spring;

#[cfg(target_arch = "wasm32")]
pub(crate) mod browser;

pub(crate) const PROPERTY_COUNT: usize = 6;
pub(crate) type Values = [f64; PROPERTY_COUNT];
pub(crate) type PartialValues = [Option<f64>; PROPERTY_COUNT];
pub(crate) const REST: Values = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
const MAX_DURATION: f64 = 30.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Property {
    X,
    Y,
    Rotate,
    ScaleX,
    ScaleY,
    Opacity,
}

impl Property {
    pub(crate) const ALL: [Self; PROPERTY_COUNT] = [
        Self::X,
        Self::Y,
        Self::Rotate,
        Self::ScaleX,
        Self::ScaleY,
        Self::Opacity,
    ];

    pub(crate) fn index(self) -> usize {
        self as usize
    }

    pub(crate) fn threshold(self) -> f64 {
        match self {
            Self::X | Self::Y => 0.05,
            Self::ScaleX | Self::ScaleY => 0.0001,
            Self::Rotate => 0.01,
            Self::Opacity => 0.001,
        }
    }

    pub(crate) fn tolerance(self) -> f64 {
        match self {
            Self::X | Self::Y => 0.25,
            Self::ScaleX | Self::ScaleY => 0.0005,
            Self::Rotate => 0.05,
            Self::Opacity => 0.004,
        }
    }

    pub(crate) fn is_translate(self) -> bool {
        matches!(self, Self::X | Self::Y)
    }
}

pub(crate) type SharedCurve = Rc<dyn Fn(f64) -> (f64, f64)>;

#[derive(Clone)]
pub(crate) struct PlayCurve {
    duration: f64,
    pub(crate) is_transition: bool,
    sample: SharedCurve,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum CurveError {
    InvalidDuration,
}

impl PlayCurve {
    pub(crate) fn new(duration: f64, sample: SharedCurve) -> Result<Self, CurveError> {
        if !duration.is_finite() || duration < 0.0 {
            return Err(CurveError::InvalidDuration);
        }
        Ok(Self {
            duration,
            is_transition: false,
            sample,
        })
    }

    pub(crate) fn duration(&self) -> f64 {
        self.duration
    }

    pub(crate) fn sample(&self, time: f64) -> (f64, f64) {
        (self.sample)(time)
    }
}

#[derive(Clone)]
enum Curve {
    Analytic(SharedCurve),
    Jump(f64),
    Fade {
        from: f64,
        return_to: Option<(f64, f64)>,
        points: [f64; 4],
    },
}

#[derive(Clone)]
pub(crate) struct Track {
    pub(crate) owner: u64,
    pub(crate) clock_owner: u64,
    start: f64,
    duration: f64,
    pub(crate) target: f64,
    curve: Curve,
    spring: Option<Spring>,
    source: Option<SharedCurve>,
    offset: f64,
}

impl Track {
    pub(crate) fn spring(
        owner: u64,
        start: f64,
        spring: Spring,
        property: Property,
        from: f64,
        to: f64,
        velocity: f64,
    ) -> Self {
        let curve = spring.solve(from, to, velocity);
        let mut track = Self::new(
            owner,
            start,
            curve.settle_time(property.threshold()),
            to,
            Curve::Analytic(Rc::new(move |t| curve.sample(t))),
        );
        track.spring = Some(curve.spring);
        track
    }

    pub(crate) fn play(owner: u64, start: f64, curve: PlayCurve) -> Self {
        let duration = curve.duration();
        let mut track = Self::new(
            owner,
            start,
            duration,
            curve.sample(duration).0,
            Curve::Analytic(curve.sample.clone()),
        );
        track.source = Some(curve.sample);
        track
    }

    /// Identity of an unmodified source curve for one-task bake reuse.
    /// Holding this Rc also prevents address reuse while a cache entry exists.
    pub(crate) fn shared_curve(&self) -> Option<SharedCurve> {
        self.source.clone()
    }

    pub(crate) fn additive(self, old: Self) -> Self {
        let start = self.start;
        let from = self.sample(start, false).0;
        let span = self.target - from;
        if span.abs() <= 1e-9 && self.spring.is_none() {
            return self;
        }
        let delta = self.target - old.target;
        let factor = if span == 0.0 { 0.0 } else { delta / span };
        let mut combined = Self::new(
            self.owner,
            start,
            self.end().max(old.end()) - start,
            self.target,
            Curve::Analytic(Rc::new({
                let new = self.clone();
                move |elapsed| {
                    let time = start + elapsed;
                    let (base, base_velocity) = old.sample(time, false);
                    let (value, velocity) = new.sample(time, false);
                    (
                        base + (value - from) * factor,
                        base_velocity + velocity * factor,
                    )
                }
            })),
        );
        combined.spring = self.spring;
        combined
    }

    pub(crate) fn rebase(
        mut self,
        property: Property,
        time: f64,
        delta: f64,
        towards: Option<f64>,
    ) -> Self {
        if let Some(spring) = self.spring
            && !towards.is_some_and(|to| (self.target + delta - to).abs() <= 1e-6)
        {
            let (from, velocity) = self.sample(time, false);
            return Self::spring(
                self.owner,
                time,
                spring,
                property,
                from + delta,
                self.target,
                velocity,
            );
        }
        self.source = None;
        self.offset += delta;
        self.target += delta;
        self
    }

    pub(crate) fn jump(owner: u64, start: f64, duration: f64, from: f64, to: f64) -> Self {
        Self::new(owner, start, duration, to, Curve::Jump(from))
    }

    pub(crate) fn fade(
        owner: u64,
        start: f64,
        duration: f64,
        from: f64,
        to: f64,
        return_to: Option<(f64, f64)>,
        points: [f64; 4],
    ) -> Self {
        Self::new(
            owner,
            start,
            duration,
            to,
            Curve::Fade {
                from,
                return_to,
                points,
            },
        )
    }

    pub(crate) fn fade_heading(&self) -> f64 {
        match self.curve {
            Curve::Fade {
                return_to: Some((to, _)),
                ..
            } => to + self.offset,
            _ => self.target,
        }
    }

    pub(crate) fn dip_return(&self, time: f64) -> Option<Self> {
        let Curve::Fade {
            return_to: Some((to, duration)),
            points,
            ..
        } = self.curve
        else {
            return None;
        };
        Some(Self::fade(
            self.owner,
            time,
            (self.end() + duration - time).max(0.0),
            self.target,
            to + self.offset,
            None,
            points,
        ))
    }

    fn new(owner: u64, start: f64, duration: f64, target: f64, curve: Curve) -> Self {
        Self {
            owner,
            clock_owner: owner,
            start,
            duration: duration.min(MAX_DURATION),
            target,
            curve,
            spring: None,
            source: None,
            offset: 0.0,
        }
    }

    pub(crate) fn end(&self) -> f64 {
        self.start + self.duration
    }

    pub(crate) fn origin(&self) -> f64 {
        self.start
    }

    pub(crate) fn duration(&self) -> f64 {
        self.duration
    }

    pub(crate) fn shift_start(&mut self, seconds: f64) {
        self.start += seconds;
    }

    pub(crate) fn is_fade(&self) -> bool {
        matches!(self.curve, Curve::Fade { .. })
    }

    pub(crate) fn is_waiting_dip(&self) -> bool {
        matches!(
            self.curve,
            Curve::Fade {
                return_to: Some(_),
                ..
            }
        )
    }

    pub(crate) fn is_jump(&self) -> bool {
        matches!(self.curve, Curve::Jump(_))
    }

    pub(crate) fn sample(&self, time: f64, is_before: bool) -> (f64, f64) {
        if time >= self.end() && !(is_before && self.is_jump() && time == self.end()) {
            return (self.target, 0.0);
        }
        let elapsed = (time - self.start).max(0.0);
        let (value, speed) = match &self.curve {
            Curve::Analytic(sample) => sample(elapsed),
            Curve::Jump(from) => (*from, 0.0),
            Curve::Fade { from, points, .. } => fade(
                *from,
                self.target - self.offset,
                elapsed,
                self.duration,
                *points,
            ),
        };
        (
            value + self.offset,
            if time < self.start { 0.0 } else { speed },
        )
    }
}

fn fade(from: f64, to: f64, elapsed: f64, duration: f64, points: [f64; 4]) -> (f64, f64) {
    let curve = cubic_bezier(points);
    let value = |t: f64| from + curve((t / duration).clamp(0.0, 1.0)) * (to - from);
    let left = (elapsed - 0.0005).max(0.0);
    let right = elapsed + 0.0005;
    (
        value(elapsed),
        (value(right) - value(left)) / (right - left),
    )
}

pub(crate) struct Model {
    pub(crate) resting: Values,
    pub(crate) tracks: [Option<Track>; PROPERTY_COUNT],
}

impl Default for Model {
    fn default() -> Self {
        Self {
            resting: REST,
            tracks: Default::default(),
        }
    }
}

impl Model {
    pub(crate) fn sample(&self, property: Property, time: f64, is_before: bool) -> (f64, f64) {
        let i = property.index();
        self.tracks[i]
            .as_ref()
            .map_or((self.resting[i], 0.0), |track| {
                track.sample(time, is_before)
            })
    }

    pub(crate) fn presented_value(&self, property: Property, time: f64) -> f64 {
        if let Some(track) = self.tracks[property.index()]
            .as_ref()
            .filter(|track| track.is_jump())
        {
            return track.sample(time.min(track.end()), true).0;
        }
        self.sample(property, time, false).0
    }
}
