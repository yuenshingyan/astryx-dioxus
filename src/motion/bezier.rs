//! CSS cubic Bézier timing, using Astryx's Newton solve and bisection fallback.

#[derive(Clone, Copy, Debug)]
struct Axis {
    a: f64,
    b: f64,
    c: f64,
}

impl Axis {
    fn new(first: f64, second: f64) -> Self {
        let c = 3.0 * first;
        let b = 3.0 * (second - first) - c;
        Self {
            a: 1.0 - c - b,
            b,
            c,
        }
    }

    fn at(self, t: f64) -> f64 {
        ((self.a * t + self.b) * t + self.c) * t
    }

    fn slope(self, t: f64) -> f64 {
        (3.0 * self.a * t + 2.0 * self.b) * t + self.c
    }

    fn parameter(self, progress: f64) -> f64 {
        let mut t = progress;
        for _ in 0..8 {
            let error = self.at(t) - progress;
            if error.abs() < 1e-7 {
                return t;
            }
            let slope = self.slope(t);
            if slope.abs() < 1e-6 {
                break;
            }
            t -= error / slope;
        }
        let (mut lo, mut hi) = (0.0, 1.0);
        t = progress;
        for _ in 0..60 {
            let value = self.at(t);
            if (value - progress).abs() < 1e-7 {
                break;
            }
            if value < progress {
                lo = t;
            } else {
                hi = t;
            }
            t = (lo + hi) / 2.0;
        }
        t
    }
}

pub(crate) fn cubic_bezier([x1, y1, x2, y2]: [f64; 4]) -> impl Fn(f64) -> f64 {
    let x = Axis::new(x1, x2);
    let y = Axis::new(y1, y2);
    move |progress| {
        if progress <= 0.0 {
            0.0
        } else if progress >= 1.0 {
            1.0
        } else {
            y.at(x.parameter(progress))
        }
    }
}

/// Analytic progress and derivative used only by native contract assertions.
#[cfg(test)]
pub(crate) fn sample([x1, y1, x2, y2]: [f64; 4], progress: f64) -> (f64, f64) {
    let x = Axis::new(x1, x2);
    let y = Axis::new(y1, y2);
    let (t, value) = if progress <= 0.0 {
        (0.0, 0.0)
    } else if progress >= 1.0 {
        (1.0, 1.0)
    } else {
        let t = x.parameter(progress);
        (t, y.at(t))
    };
    let dx = x.slope(t);
    (value, if dx == 0.0 { 0.0 } else { y.slope(t) / dx })
}
