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

/// A photo transform relative to its fitted top-left corner, as in the pinned core.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct ZoomTransform {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) scale: f64,
}

impl ZoomTransform {
    pub(super) const IDENTITY: Self = Self {
        x: 0.0,
        y: 0.0,
        scale: 1.0,
    };
}

#[derive(Clone, Copy)]
pub(super) struct ZoomGeometry {
    pub(super) size: Size,
    pub(super) fitted: Size,
    pub(super) min_scale: f64,
    pub(super) max_scale: f64,
}

impl ZoomGeometry {
    pub(super) fn new(
        size: Size,
        fitted: Size,
        natural_width: f64,
        pixel_ratio: f64,
        pixel_multiple: f64,
    ) -> Self {
        let fill = if fitted.width > 0.0 && fitted.height > 0.0 {
            2.0_f64
                .max(size.width / fitted.width)
                .max(size.height / fitted.height)
        } else {
            2.0
        };
        let max_scale = if fitted.width > 0.0 && natural_width > 0.0 && pixel_ratio > 0.0 {
            fill.max(pixel_multiple * natural_width / (fitted.width * pixel_ratio))
        } else {
            fill
        };
        Self {
            size,
            fitted,
            min_scale: 1.0,
            max_scale,
        }
    }

    /// The photo's top must pass the screen bottom, even for a short stage.
    pub(super) fn dismiss_exit_y(self, shown: ZoomTransform, viewport_bottom: f64) -> f64 {
        let fit_y = (self.size.height - self.fitted.height) / 2.0;
        shown.y.max(viewport_bottom.max(self.size.height) - fit_y) + 1.0
    }

    pub(super) fn is_zoomed(self, transform: ZoomTransform) -> bool {
        transform.scale > self.min_scale + 0.001
    }

    pub(super) fn ranges(self, scale: f64) -> [(f64, f64); 2] {
        let range = |size: f64, fitted: f64| {
            let fit_start = (size - fitted) / 2.0;
            if fitted * scale <= size {
                let centred = (size - fitted * scale) / 2.0 - fit_start;
                (centred, centred)
            } else {
                (size - fitted * scale - fit_start, 0.0 - fit_start)
            }
        };
        [
            range(self.size.width, self.fitted.width),
            range(self.size.height, self.fitted.height),
        ]
    }

    pub(super) fn resting(self, transform: ZoomTransform) -> ZoomTransform {
        let [(min_x, max_x), (min_y, max_y)] = self.ranges(transform.scale);
        ZoomTransform {
            x: transform.x.clamp(min_x, max_x),
            y: transform.y.clamp(min_y, max_y),
            ..transform
        }
    }

    pub(super) fn transform_for_pose(self, pose: Pose) -> ZoomTransform {
        ZoomTransform {
            x: pose.offset.x + self.fitted.width * (1.0 - pose.scale) / 2.0,
            y: pose.offset.y + pose.drag_y + self.fitted.height * (1.0 - pose.scale) / 2.0,
            scale: pose.scale,
        }
    }

    pub(super) fn pose(self, transform: ZoomTransform, drag_y: f64) -> Pose {
        Pose {
            offset: Point::new(
                transform.x + self.fitted.width * (transform.scale - 1.0) / 2.0,
                transform.y + self.fitted.height * (transform.scale - 1.0) / 2.0 - drag_y,
            ),
            scale: transform.scale,
            drag_y,
        }
    }

    pub(super) fn zoom_target(self, from: ZoomTransform, point: Point) -> ZoomTransform {
        if self.is_zoomed(from) {
            return self.resting(ZoomTransform {
                scale: self.min_scale,
                ..ZoomTransform::IDENTITY
            });
        }
        let scale = 2.0_f64.clamp(self.min_scale, self.max_scale);
        let fit_x = (self.size.width - self.fitted.width) / 2.0;
        let fit_y = (self.size.height - self.fitted.height) / 2.0;
        self.resting(ZoomTransform {
            x: point.x - fit_x - (point.x - fit_x - from.x) * scale / from.scale,
            y: point.y - fit_y - (point.y - fit_y - from.y) * scale / from.scale,
            scale,
        })
    }

    pub(super) fn release_target(self, shown: ZoomTransform, point: Point) -> ZoomTransform {
        let scale = shown.scale.clamp(self.min_scale, self.max_scale);
        if scale == shown.scale {
            return shown;
        }
        let fit_x = (self.size.width - self.fitted.width) / 2.0;
        let fit_y = (self.size.height - self.fitted.height) / 2.0;
        self.resting(ZoomTransform {
            x: point.x - fit_x - (point.x - fit_x - shown.x) * scale / shown.scale,
            y: point.y - fit_y - (point.y - fit_y - shown.y) * scale / shown.scale,
            scale,
        })
    }

    pub(super) fn resized(self, before: Self, transform: ZoomTransform) -> ZoomTransform {
        if !before.is_zoomed(transform) {
            return ZoomTransform {
                scale: self.min_scale,
                ..ZoomTransform::IDENTITY
            };
        }
        let ratio = if self.fitted.width > 0.0 {
            before.fitted.width / self.fitted.width
        } else {
            1.0
        };
        let scale = (transform.scale * ratio).clamp(self.min_scale, self.max_scale);
        let u = (before.fitted.width / 2.0 - transform.x) / transform.scale;
        let v = (before.fitted.height / 2.0 - transform.y) / transform.scale;
        self.resting(ZoomTransform {
            x: self.fitted.width / 2.0 - u * (self.fitted.width / before.fitted.width) * scale,
            y: self.fitted.height / 2.0 - v * (self.fitted.height / before.fitted.height) * scale,
            scale,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{Bounds, Point, Pose, Size, ZoomGeometry, ZoomTransform};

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
    fn source_top_left_motion_round_trips_the_gesture_pose() {
        let geometry = ZoomGeometry::new(
            STAGE.size,
            Size {
                width: 400.0,
                height: 200.0,
            },
            1600.0,
            2.0,
            6.0,
        );
        assert_eq!(geometry.max_scale, 12.0);
        let target = geometry.zoom_target(ZoomTransform::IDENTITY, Point::new(270.0, 180.0));
        assert_eq!(
            target,
            ZoomTransform {
                x: -270.0,
                y: -130.0,
                scale: 2.0
            }
        );
        assert!(geometry.is_zoomed(target));
        let pose = geometry.pose(target, 7.0);
        assert_eq!(pose.offset, Point::new(-70.0, -37.0));
        assert_eq!(geometry.transform_for_pose(pose), target);
        assert_eq!(
            geometry.zoom_target(target, Point::default()),
            ZoomTransform::IDENTITY
        );
        assert_eq!(geometry.release_target(target, Point::default()), target);
        assert_eq!(
            geometry.release_target(
                ZoomTransform {
                    x: 100.0,
                    y: 50.0,
                    scale: 0.5
                },
                Point::new(200.0, 150.0)
            ),
            ZoomTransform::IDENTITY
        );
    }

    #[test]
    fn resize_preserves_the_photo_point_and_its_screen_size() {
        let before = ZoomGeometry::new(
            STAGE.size,
            Size {
                width: 400.0,
                height: 200.0,
            },
            1600.0,
            2.0,
            6.0,
        );
        let after = ZoomGeometry::new(
            Size {
                width: 200.0,
                height: 150.0,
            },
            Size {
                width: 200.0,
                height: 100.0,
            },
            1600.0,
            2.0,
            6.0,
        );
        assert_eq!(
            after.resized(
                before,
                ZoomTransform {
                    x: -270.0,
                    y: -130.0,
                    scale: 2.0
                }
            ),
            ZoomTransform {
                x: -370.0,
                y: -180.0,
                scale: 4.0
            }
        );
        assert_eq!(
            after.resized(before, ZoomTransform::IDENTITY),
            ZoomTransform::IDENTITY
        );
        assert_eq!(before.ranges(1.0), [(0.0, 0.0), (0.0, 0.0)]);
    }

    #[test]
    fn dismiss_exit_clears_the_screen_below_a_short_photo_stage() {
        let geometry = ZoomGeometry::new(
            Size {
                width: 400.0,
                height: 300.0,
            },
            Size {
                width: 400.0,
                height: 200.0,
            },
            1600.0,
            1.0,
            6.0,
        );
        assert_eq!(
            geometry.dismiss_exit_y(
                ZoomTransform {
                    y: 125.0,
                    ..ZoomTransform::IDENTITY
                },
                700.0
            ),
            651.0
        );
        assert_eq!(
            geometry.dismiss_exit_y(
                ZoomTransform {
                    y: 800.0,
                    ..ZoomTransform::IDENTITY
                },
                700.0
            ),
            801.0
        );
        assert_eq!(
            geometry.dismiss_exit_y(ZoomTransform::IDENTITY, 100.0),
            251.0
        );
    }

    #[test]
    fn pinch_span_and_center_keep_fractional_pointer_coordinates() {
        let a = Point::new(2.25, 5.5);
        let b = Point::new(5.25, 9.5);
        assert_eq!(b.delta_from(a).length(), 5.0);
        assert_eq!(a.midpoint(b), Point::new(3.75, 7.5));
    }
}
