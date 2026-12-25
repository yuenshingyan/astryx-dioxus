pub(super) fn is_mouse_pick(
    explicit_pointer: Option<&str>,
    synthetic_press_pointer: Option<&str>,
    same_row_release_pointer: Option<&str>,
    detail: f64,
    fires_touch_events: bool,
) -> bool {
    // Keyboard and assistive clicks have no pointer metadata and no click count.
    // Only counted clicks may fall back to the release or source capabilities.
    [explicit_pointer, synthetic_press_pointer]
        .into_iter()
        .chain((detail > 0.0).then_some(same_row_release_pointer))
        .flatten()
        .find(|pointer| !pointer.is_empty())
        .map_or(detail > 0.0 && !fires_touch_events, |pointer| {
            pointer == "mouse"
        })
}

#[cfg(test)]
mod tests {
    use super::is_mouse_pick;

    #[test]
    fn pointer_type_takes_precedence_over_press_release_and_capabilities() {
        assert!(is_mouse_pick(Some("mouse"), None, Some("touch"), 1.0, true));
        assert!(!is_mouse_pick(Some("pen"), Some("mouse"), None, 0.0, false));
    }

    #[test]
    fn nav_heading_synthetic_release_carries_the_held_pointer_type() {
        assert!(is_mouse_pick(None, Some("mouse"), None, 0.0, false));
        assert!(!is_mouse_pick(None, Some("touch"), None, 0.0, false));
        assert!(!is_mouse_pick(None, Some("pen"), None, 0.0, false));
    }

    #[test]
    fn plain_counted_clicks_check_the_matching_release_then_source_capabilities() {
        assert!(is_mouse_pick(Some(""), None, Some("mouse"), 1.0, true));
        assert!(!is_mouse_pick(None, None, Some("pen"), 1.0, false));
        assert!(is_mouse_pick(None, None, None, 1.0, false));
        assert!(!is_mouse_pick(None, None, Some(""), 1.0, true));
        assert!(!is_mouse_pick(None, None, Some("mouse"), 0.0, false));
        assert!(!is_mouse_pick(None, None, None, 0.0, false));
    }
}
