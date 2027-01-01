#[derive(Clone, Copy)]
pub(super) enum Pan {
    Horizontal(f64),
    Vertical(f64),
}

impl Pan {
    pub(super) fn from_displacement(dx: f64, dy: f64) -> Option<Self> {
        // Wait out a little touch slop, but decide before WebKit commits to scrolling.
        if dx.abs().max(dy.abs()) < 5.0 {
            None
        } else if dy.abs() >= dx.abs() {
            Some(Self::Vertical(dy))
        } else {
            Some(Self::Horizontal(dx))
        }
    }

    pub(super) fn is_absorbed(
        self,
        extent: f64,
        offset: f64,
        is_rtl: bool,
        contains_overscroll: bool,
    ) -> bool {
        if extent <= 1.0 {
            return false;
        }
        let (min, max) = if is_rtl && matches!(self, Self::Horizontal(_)) {
            (-extent, 0.0)
        } else {
            (0.0, extent)
        };
        let (Self::Horizontal(delta) | Self::Vertical(delta)) = self;
        // A finger moving toward the end pulls content toward the start.
        contains_overscroll
            || if delta > 0.0 {
                offset > min + 0.5
            } else {
                offset < max - 0.5
            }
    }
}

#[cfg(test)]
mod tests {
    use super::Pan;

    #[test]
    fn gesture_waits_for_slop_then_uses_dominant_axis() {
        assert!(Pan::from_displacement(2.0, 2.0).is_none());
        assert!(
            matches!(Pan::from_displacement(-5.0, 2.0), Some(Pan::Horizontal(dx)) if dx == -5.0)
        );
        assert!(matches!(Pan::from_displacement(5.0, 5.0), Some(Pan::Vertical(dy)) if dy == 5.0));
    }

    #[test]
    fn scroll_edges_and_overscroll_containment_determine_pan_consumption() {
        assert!(!Pan::Vertical(8.0).is_absorbed(80.0, 0.0, false, false));
        assert!(Pan::Vertical(8.0).is_absorbed(80.0, 0.0, false, true));
        assert!(!Pan::Vertical(-8.0).is_absorbed(80.0, 79.75, false, false));
        assert!(Pan::Vertical(-8.0).is_absorbed(80.0, 65.0, false, false));
        assert!(!Pan::Vertical(8.0).is_absorbed(1.0, 0.0, false, true));
    }

    #[test]
    fn rtl_horizontal_offsets_have_a_negative_range() {
        assert!(Pan::Horizontal(8.0).is_absorbed(80.0, 0.0, true, false));
        assert!(!Pan::Horizontal(8.0).is_absorbed(80.0, -80.0, true, false));
        assert!(Pan::Horizontal(-8.0).is_absorbed(80.0, -80.0, true, false));
        assert!(!Pan::Horizontal(-8.0).is_absorbed(80.0, 0.0, true, false));
    }
}
