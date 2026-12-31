// Adapted from Astryx Layer/gestureCounter.ts. See THIRD_PARTY_NOTICES.md.

#[cfg(target_arch = "wasm32")]
pub(crate) mod browser;

const TAP_MOVEMENT_LIMIT: f64 = 10.0;

/// Recognizes one click following a qualifying pointer press. Feed it the
/// shared input stream in delivery order; it does not install DOM listeners.
/// Record identity should distinguish successive registrations of one element.
pub(crate) struct TruncationTapRecognizer<Record> {
    tap: Option<Tap<Record>>,
}

struct Tap<Record> {
    record: Record,
    pointer_id: i32,
    origin: (f64, f64),
    phase: TapPhase,
}

#[derive(PartialEq, Eq)]
enum TapPhase {
    Pressed,
    Released,
}

impl<Record> Default for TruncationTapRecognizer<Record> {
    fn default() -> Self {
        Self { tap: None }
    }
}

impl<Record> TruncationTapRecognizer<Record> {
    /// Clears the old verdict on a new press, keyboard input, scroll, or reset.
    /// Call on pointerdown before evaluating candidate records, even if none qualify.
    pub(crate) fn forget(&mut self) {
        self.tap = None;
    }

    /// Offers a candidate from the current pointerdown. The last qualifying
    /// candidate wins; rejecting a candidate does not clear an earlier offer.
    pub(crate) fn press(
        &mut self,
        record: Record,
        pointer_id: i32,
        origin: (f64, f64),
        is_primary: bool,
        button: i16,
    ) {
        if is_primary && button == 0 {
            self.tap = Some(Tap {
                record,
                pointer_id,
                origin,
                phase: TapPhase::Pressed,
            });
        }
    }

    /// Cancels the matching press beyond ten CSS pixels from its original point.
    pub(crate) fn move_pointer(&mut self, pointer_id: i32, point: (f64, f64)) {
        if self.tap.as_ref().is_some_and(|tap| {
            tap.pointer_id == pointer_id
                && (point.0 - tap.origin.0).hypot(point.1 - tap.origin.1) > TAP_MOVEMENT_LIMIT
        }) {
            self.forget();
        }
    }

    /// Completes a matching release only when its target is inside the record.
    pub(crate) fn release(&mut self, pointer_id: i32, is_inside: impl FnOnce(&Record) -> bool) {
        let Some(tap) = self.tap.as_mut().filter(|tap| tap.pointer_id == pointer_id) else {
            return;
        };
        if is_inside(&tap.record) {
            tap.phase = TapPhase::Released;
        } else {
            self.forget();
        }
    }

    /// Cancels only the pending verdict for this pointer.
    pub(crate) fn cancel(&mut self, pointer_id: i32) {
        self.release(pointer_id, |_| false);
    }

    /// Consumes the verdict on any click. It answers only a completed tap on a
    /// connected record containing the click target, as checked by the adapter.
    pub(crate) fn click(
        &mut self,
        is_connected_and_inside: impl FnOnce(&Record) -> bool,
    ) -> Option<Record> {
        let tap = self.tap.take()?;
        (tap.phase == TapPhase::Released && is_connected_and_inside(&tap.record))
            .then_some(tap.record)
    }
}

impl<Record: PartialEq> TruncationTapRecognizer<Record> {
    /// Invalidates a pending verdict only for the specific disposed record.
    pub(crate) fn dispose(&mut self, record: &Record) {
        if self.tap.as_ref().is_some_and(|tap| &tap.record == record) {
            self.forget();
        }
    }
}
