//! Astryx `gestures/touchAction.ts` at 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`.

const LEFT: u8 = 1;
const RIGHT: u8 = 2;
const UP: u8 = 4;
const DOWN: u8 = 8;
const PINCH: u8 = 16;
const DOUBLE: u8 = 32;
const PANS: u8 = LEFT | RIGHT | UP | DOWN | PINCH;

fn tokens(value: &str) -> u8 {
    if value.trim().is_empty() {
        return PANS | DOUBLE;
    }
    value.split_whitespace().fold(0, |bits, token| {
        bits | match token {
            "auto" => PANS | DOUBLE,
            "manipulation" => PANS,
            "pan-x" => LEFT | RIGHT,
            "pan-y" => UP | DOWN,
            "pan-left" => LEFT,
            "pan-right" => RIGHT,
            "pan-up" => UP,
            "pan-down" => DOWN,
            "pinch-zoom" => PINCH,
            _ => 0,
        }
    })
}

/// Never grant a native action that either the author or recognizer forbids.
pub(crate) fn intersect_touch_action(derived: &str, author: &str) -> String {
    let both = tokens(derived) & tokens(author);
    if both & PANS == PANS {
        return if both & DOUBLE != 0 {
            "auto"
        } else {
            "manipulation"
        }
        .into();
    }
    let mut parts = Vec::new();
    for (axis, first, last, start, end) in [
        ("pan-x", "pan-left", "pan-right", LEFT, RIGHT),
        ("pan-y", "pan-up", "pan-down", UP, DOWN),
    ] {
        match (both & start != 0, both & end != 0) {
            (true, true) => parts.push(axis),
            (true, false) => parts.push(first),
            (false, true) => parts.push(last),
            (false, false) => {}
        }
    }
    if both & PINCH != 0 {
        parts.push("pinch-zoom");
    }
    if parts.is_empty() {
        "none".into()
    } else {
        parts.join(" ")
    }
}

#[derive(Clone, Copy)]
pub(crate) struct AllowedPans {
    pub(crate) x: bool,
    pub(crate) y: bool,
}

pub(crate) fn parse_touch_action(value: &str) -> AllowedPans {
    let bits = tokens(value);
    AllowedPans {
        x: bits & (LEFT | RIGHT) != 0,
        y: bits & (UP | DOWN) != 0,
    }
}
