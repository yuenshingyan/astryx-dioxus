pub(super) const TOLERANCE: f64 = 1.0;

pub(super) fn scroll_edges(range: f64, scroll_left: f64, is_rtl: bool) -> [bool; 3] {
    if range <= TOLERANCE {
        return [false; 3];
    }
    let offset = if is_rtl { -scroll_left } else { scroll_left }.clamp(0.0, range);
    [offset > TOLERANCE, range - offset > TOLERANCE, true]
}
