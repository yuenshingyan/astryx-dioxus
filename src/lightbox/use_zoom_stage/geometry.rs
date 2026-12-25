#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Point {
    pub(super) x: f64,
    pub(super) y: f64,
}

impl Point {
    pub(super) const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub(super) fn delta_from(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y)
    }

    pub(super) fn length(self) -> f64 {
        self.x.hypot(self.y)
    }

    pub(super) fn midpoint(self, other: Self) -> Self {
        Self::new((self.x + other.x) / 2.0, (self.y + other.y) / 2.0)
    }
}

#[derive(Clone, Copy)]
pub(super) struct Size {
    pub(super) width: f64,
    pub(super) height: f64,
}

#[derive(Clone, Copy)]
pub(super) struct Bounds {
    pub(super) origin: Point,
    pub(super) size: Size,
}

impl Bounds {
    pub(super) fn center(self) -> Point {
        Point::new(
            self.origin.x + self.size.width / 2.0,
            self.origin.y + self.size.height / 2.0,
        )
    }

    fn contains(self, at: Point) -> bool {
        at.x >= self.origin.x
            && at.x <= self.origin.x + self.size.width
            && at.y >= self.origin.y
            && at.y <= self.origin.y + self.size.height
    }

    pub(super) fn fit(self, natural: Size) -> Size {
        if natural.width == 0.0 {
            return self.size;
        }
        let ratio = (self.size.width / natural.width).min(self.size.height / natural.height);
        Size {
            width: natural.width * ratio,
            height: natural.height * ratio,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Pose {
    pub(super) scale: f64,
    pub(super) offset: Point,
    pub(super) drag_y: f64,
}

impl Default for Pose {
    fn default() -> Self {
        Self {
            scale: 1.0,
            offset: Point::default(),
            drag_y: 0.0,
        }
    }
}

impl Pose {
    pub(super) fn bound_pan(&mut self, bounds: Bounds, fitted: Size) {
        let x_limit = ((fitted.width * self.scale - bounds.size.width) / 2.0).max(0.0);
        let y_limit = ((fitted.height * self.scale - bounds.size.height) / 2.0).max(0.0);
        self.offset.x = self.offset.x.clamp(-x_limit, x_limit);
        self.offset.y = self.offset.y.clamp(-y_limit, y_limit);
    }

    pub(super) fn hits_image(self, bounds: Bounds, fitted: Size, at: Point) -> bool {
        if !bounds.contains(at) {
            return false;
        }
        let center = bounds.center();
        (at.x - (center.x + self.offset.x)).abs() <= fitted.width * self.scale / 2.0
            && (at.y - (center.y + self.offset.y + self.drag_y)).abs()
                <= fitted.height * self.scale / 2.0
    }

    pub(super) fn zoom_at(&mut self, bounds: Bounds, next: f64, from: Point, to: Point) {
        let center = bounds.center();
        let next = next.clamp(1.0, 5.0);
        let factor = next / self.scale;
        self.offset.x = to.x - center.x - (from.x - center.x - self.offset.x) * factor;
        self.offset.y = to.y - center.y - (from.y - center.y - self.offset.y) * factor;
        self.scale = next;
        self.drag_y = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::{Bounds, Point, Pose, Size};

    const STAGE: Bounds = Bounds {
        origin: Point::new(100.0, 200.0),
        size: Size {
            width: 400.0,
            height: 300.0,
        },
    };

    #[test]
    fn hit_test_follows_the_fitted_photo_drag_and_stage_clip() {
        let fitted = STAGE.fit(Size {
            width: 1600.0,
            height: 800.0,
        });
        let mut pose = Pose::default();
        assert!(!pose.hits_image(STAGE, fitted, Point::new(300.0, 249.0)));
        assert!(pose.hits_image(STAGE, fitted, Point::new(300.0, 250.0)));
        pose.drag_y = 100.0;
        assert!(!pose.hits_image(STAGE, fitted, Point::new(300.0, 349.0)));
        assert!(pose.hits_image(STAGE, fitted, Point::new(300.0, 350.0)));
        assert!(!pose.hits_image(STAGE, fitted, Point::new(300.0, 501.0)));
    }

    #[test]
    fn anchored_zoom_and_pinching_keep_the_content_point_under_the_gesture() {
        let mut pose = Pose::default();
        let from = Point::new(370.0, 380.0);
        let to = Point::new(380.0, 400.0);
        pose.zoom_at(STAGE, 2.0, from, to);
        assert_eq!(pose.scale, 2.0);
        assert_eq!(pose.offset, Point::new(-60.0, -10.0));
        pose.zoom_at(STAGE, 8.0, to, to);
        assert_eq!(pose.scale, 5.0);
        assert_eq!(pose.offset, Point::new(-270.0, -100.0));
    }

    #[test]
    fn pan_cannot_expose_empty_space_on_axes_that_fill_the_stage() {
        let fitted = STAGE.fit(Size {
            width: 2400.0,
            height: 600.0,
        });
        let mut pose = Pose {
            scale: 2.0,
            offset: Point::new(-500.0, 500.0),
            drag_y: 0.0,
        };
        pose.bound_pan(STAGE, fitted);
        assert_eq!(pose.offset, Point::new(-200.0, 0.0));
        pose.zoom_at(STAGE, 0.5, STAGE.center(), STAGE.center());
        pose.bound_pan(STAGE, fitted);
        assert_eq!(pose.scale, 1.0);
        assert_eq!(pose.offset, Point::default());
    }

    #[test]
    fn pinch_span_and_center_keep_fractional_pointer_coordinates() {
        let a = Point::new(2.25, 5.5);
        let b = Point::new(5.25, 9.5);
        assert_eq!(b.delta_from(a).length(), 5.0);
        assert_eq!(a.midpoint(b), Point::new(3.75, 7.5));
    }
}
