// Adapted from Astryx utils/hitArea. See THIRD_PARTY_NOTICES.md.

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
pub(crate) use self::browser::HitAreaWatch;

#[derive(Clone, Copy)]
struct Rect {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
}

#[derive(Clone, Copy, Default)]
struct Insets {
    top: f64,
    right: f64,
    bottom: f64,
    left: f64,
}

impl Rect {
    fn growth(self) -> Insets {
        Insets::symmetric(
            44.0 - (self.right - self.left),
            44.0 - (self.bottom - self.top),
        )
    }

    fn grow(self, inset: Insets) -> Self {
        Self {
            left: self.left - inset.left,
            right: self.right + inset.right,
            top: self.top - inset.top,
            bottom: self.bottom + inset.bottom,
        }
    }

    fn intersects(self, other: Self) -> bool {
        self.left < other.right
            && other.left < self.right
            && self.top < other.bottom
            && other.top < self.bottom
    }
}

impl Insets {
    fn symmetric(x: f64, y: f64) -> Self {
        let x = x.max(0.0) / 2.0;
        let y = y.max(0.0) / 2.0;
        Self {
            top: y,
            right: x,
            bottom: y,
            left: x,
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn sides(self) -> [f64; 4] {
        [self.top, self.right, self.bottom, self.left]
    }
}

fn clamped_insets(target: Rect, neighbours: impl IntoIterator<Item = Rect>) -> Insets {
    let full = target.growth();
    let mut insets = full;
    let reach = target.grow(full);
    for rect in neighbours {
        let x = (rect.left - target.right).max(target.left - rect.right);
        let y = (rect.top - target.bottom).max(target.top - rect.bottom);
        if x < 0.0 && y < 0.0 {
            return Insets::default();
        }
        let half = Insets::symmetric(x, y);
        let other = rect.grow(rect.growth());
        if !reach.intersects(rect.grow(half))
            && !other.intersects(target.grow(half))
            && !reach.intersects(other)
        {
            continue;
        }
        let (side, limit) = if x >= y {
            if rect.left >= target.right {
                (&mut insets.right, half.right)
            } else {
                (&mut insets.left, half.left)
            }
        } else if rect.top >= target.bottom {
            (&mut insets.bottom, half.bottom)
        } else {
            (&mut insets.top, half.top)
        };
        *side = side.min(limit);
    }
    insets
}

#[cfg(test)]
mod tests {
    use super::{Rect, clamped_insets};

    fn target(left: f64, top: f64) -> Rect {
        Rect {
            left,
            right: left + 20.0,
            top,
            bottom: top + 20.0,
        }
    }

    #[test]
    fn isolated_control_expands_to_44_pixels() {
        let inset = clamped_insets(target(0.0, 0.0), []);
        assert_eq!(
            [inset.top, inset.right, inset.bottom, inset.left],
            [12.0; 4]
        );
    }

    #[test]
    fn sharing_does_not_cross_midpoints_or_expand_over_existing_overlap() {
        let inset = clamped_insets(target(0.0, 0.0), [target(26.0, 0.0), target(0.0, 30.0)]);
        assert_eq!(
            [inset.top, inset.right, inset.bottom, inset.left],
            [12.0, 3.0, 5.0, 12.0]
        );
        let inset = clamped_insets(target(0.0, 0.0), [target(15.0, 15.0)]);
        assert_eq!([inset.top, inset.right, inset.bottom, inset.left], [0.0; 4]);
    }
}
