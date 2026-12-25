use std::collections::HashSet;

use std::fmt::Write;

const CLICK_WINDOW_MS: f64 = 800.0;
const STRAY_PRESS_MS: f64 = 10_000.0;

/// A newer free press supersedes compatibility events from an earlier hold,
/// even if a different held pointer is still down.
#[derive(Default)]
enum LastPress {
    #[default]
    Free,
    Held,
}

#[derive(Default)]
pub(super) struct HeldPresses {
    pointers: HashSet<i32>,
    touches: HashSet<i32>,
    last_press: LastPress,
    click_until: Option<f64>,
}

impl HeldPresses {
    pub(super) fn has_pointer(&self, id: i32) -> bool {
        self.pointers.contains(&id)
    }

    pub(super) fn pointer_started(&mut self, id: i32, is_held: bool) {
        if is_held {
            self.pointers.insert(id);
            self.last_press = LastPress::Held;
        } else {
            self.pointers.remove(&id);
            self.free_press_started();
        }
    }

    pub(super) fn pointer_ended(&mut self, id: i32, now: f64) {
        self.pointers.remove(&id);
        self.press_ended(now);
    }

    pub(super) fn retain_live_touches(&mut self, live: impl IntoIterator<Item = i32>) {
        let live: HashSet<_> = live.into_iter().collect();
        self.touches.retain(|id| live.contains(id));
    }

    pub(super) fn touches_started(&mut self, changed: &[i32], held: &[i32]) {
        if held.is_empty() {
            self.remove_touches(changed);
            self.free_press_started();
        } else {
            self.touches.extend(held);
            self.last_press = LastPress::Held;
        }
    }

    pub(super) fn has_touch(&self, id: i32) -> bool {
        self.touches.contains(&id)
    }

    pub(super) fn touches_ended(&mut self, changed: &[i32], now: f64) {
        self.remove_touches(changed);
        self.press_ended(now);
    }

    pub(super) fn claims_compatibility_press(&self, now: f64) -> bool {
        matches!(self.last_press, LastPress::Held)
            && (self.is_down() || self.click_until.is_some_and(|end| now <= end))
    }

    /// Time to keep listening after the last layer releases. An unmatched
    /// press cannot retain a window subscription indefinitely.
    pub(super) fn tail_delay(&self, now: f64) -> Option<f64> {
        if self.is_down() {
            return Some(STRAY_PRESS_MS);
        }
        self.click_until
            .map(|end| end - now)
            .filter(|wait| *wait > 0.0)
    }

    fn remove_touches(&mut self, changed: &[i32]) {
        changed.iter().for_each(|id| {
            self.touches.remove(id);
        });
    }

    fn is_down(&self) -> bool {
        !self.pointers.is_empty() || !self.touches.is_empty()
    }

    fn free_press_started(&mut self) {
        self.last_press = LastPress::Free;
        self.click_until = None;
    }

    fn press_ended(&mut self, now: f64) {
        self.click_until = Some(now + CLICK_WINDOW_MS);
    }
}

const OPENING_HALF_SIDE: f64 = 2.0;

#[derive(Clone, Copy)]
struct Opening {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
}

impl Opening {
    fn overlaps(self, other: Self) -> bool {
        self.left < other.right
            && other.left < self.right
            && self.top < other.bottom
            && other.top < self.bottom
    }

    fn union(self, other: Self) -> Self {
        Self {
            left: self.left.min(other.left),
            right: self.right.max(other.right),
            top: self.top.min(other.top),
            bottom: self.bottom.max(other.bottom),
        }
    }
}

/// Reverse-wound openings make holes in the viewport under the nonzero rule.
/// Overlaps must be merged or two reverse windings would close the hole again.
pub(super) fn clip_path(points: impl IntoIterator<Item = (f64, f64)>) -> Option<String> {
    let mut openings = Vec::<Opening>::new();
    for (x, y) in points {
        let mut opening = Opening {
            left: x - OPENING_HALF_SIDE,
            right: x + OPENING_HALF_SIDE,
            top: y - OPENING_HALF_SIDE,
            bottom: y + OPENING_HALF_SIDE,
        };
        while let Some(index) = openings.iter().rposition(|other| opening.overlaps(*other)) {
            opening = opening.union(openings.remove(index));
        }
        openings.push(opening);
    }
    if openings.is_empty() {
        return None;
    }
    let mut path = String::from("polygon(0 0, 100% 0, 100% 100%, 0 100%");
    for Opening {
        left,
        right,
        top,
        bottom,
    } in openings
    {
        let _ = write!(
            path,
            ", 0 {top}px, {left}px {top}px, {left}px {bottom}px, {right}px {bottom}px, {right}px {top}px, 0 {top}px"
        );
    }
    path.push(')');
    Some(path)
}
