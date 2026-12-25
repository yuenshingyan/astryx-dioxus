#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct InputPoint {
    pub(crate) x: f64,
    pub(crate) y: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum PressUpdate {
    Keep,
    Set(InputPoint),
    Remove,
}

pub(super) fn is_press_end(event_type: &str) -> bool {
    matches!(event_type, "pointerup" | "pointercancel")
}

pub(super) fn press_update(
    pointer_type: &str,
    event_type: &str,
    point: Option<InputPoint>,
    is_down: bool,
) -> PressUpdate {
    if !matches!(pointer_type, "touch" | "pen") {
        return PressUpdate::Keep;
    }
    if is_press_end(event_type) {
        return PressUpdate::Remove;
    }
    match point {
        Some(point) if event_type == "pointerdown" || (event_type == "pointermove" && is_down) => {
            PressUpdate::Set(point)
        }
        _ => PressUpdate::Keep,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum InputClaim {
    #[default]
    Continue,
    Claim,
}

pub(super) fn first_insert_index(
    is_first: bool,
    mut existing: impl Iterator<Item = bool>,
) -> Option<usize> {
    if !is_first {
        return None;
    }
    existing.position(|is_first| !is_first)
}

/// Only first subscribers may claim. Snapshot additions wait; removals take effect now.
pub(super) fn deliver<T>(
    snapshot: impl IntoIterator<Item = T>,
    is_subscribed: impl Fn(&T) -> bool,
    mut invoke: impl FnMut(&T) -> (bool, InputClaim),
) {
    for subscriber in snapshot {
        if !is_subscribed(&subscriber) {
            continue;
        }
        if matches!(invoke(&subscriber), (true, InputClaim::Claim)) {
            break;
        }
    }
}
