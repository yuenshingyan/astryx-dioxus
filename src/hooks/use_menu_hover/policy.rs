const REOPEN_COOLDOWN_MS: f64 = 300.0;
const PIN_WINDOW_MS: f64 = 500.0;

#[derive(Clone, Copy, Default)]
pub(super) struct Preview {
    opened_at: Option<f64>,
    closed_at: Option<f64>,
}

impl Preview {
    pub(super) fn can_open(self, now: f64) -> bool {
        self.closed_at
            .is_none_or(|closed_at| now - closed_at >= REOPEN_COOLDOWN_MS)
    }

    pub(super) fn leave(&mut self, is_owned: bool) -> bool {
        self.closed_at = None;
        self.opened_at.is_some() && !is_owned
    }

    pub(super) fn open(&mut self, now: f64) {
        self.opened_at = Some(now);
    }

    pub(super) fn hide(&mut self) {
        self.opened_at = None;
    }

    pub(super) fn closed(&mut self, now: f64) {
        self.hide();
        // A panel that covered its trigger can generate an enter as it disappears.
        self.closed_at = Some(now);
    }

    pub(super) fn activate(&mut self, detail: Option<i32>, now: f64) -> bool {
        // Confirm a fresh preview without a second toggle. Keyboard activation
        // confirms a preview regardless of how long it has been open.
        self.opened_at
            .take()
            .is_some_and(|opened_at| detail == Some(0) || now - opened_at < PIN_WINDOW_MS)
    }
}

#[cfg(test)]
mod tests {
    use super::Preview;

    #[test]
    fn close_rejects_a_synthetic_enter_until_cooldown_or_a_mouse_leave() {
        let mut preview = Preview::default();
        assert!(preview.can_open(10.0));
        preview.open(25.0);
        preview.closed(50.0);
        assert!(!preview.can_open(349.0));
        assert!(preview.can_open(350.0));
        assert!(!preview.leave(false));
        assert!(preview.can_open(51.0));
    }

    #[test]
    fn only_a_preview_closes_when_leaving_both_elements() {
        let mut preview = Preview::default();
        assert!(!preview.leave(false));
        preview.open(10.0);
        assert!(!preview.leave(true));
        assert!(preview.leave(false));
        preview.hide();
        assert!(!preview.leave(false));
    }

    #[test]
    fn confirming_a_preview_consumes_it_and_stops_future_hover_dismissal() {
        let mut preview = Preview::default();
        preview.open(10.0);
        assert!(preview.activate(Some(1), 509.0));
        assert!(!preview.leave(false));
        assert!(!preview.activate(Some(0), 509.0));
        preview.open(10.0);
        assert!(!preview.activate(Some(1), 510.0));
        preview.open(10.0);
        assert!(preview.activate(Some(0), 2_000.0));
    }
}
