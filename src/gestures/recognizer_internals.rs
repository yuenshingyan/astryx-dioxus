// Copyright (c) Meta Platforms, Inc. and affiliates.

use super::pan_gesture_recognizer::PanGestureRecognizer;

pub(crate) fn shares_touches(a: &PanGestureRecognizer, b: &PanGestureRecognizer) -> bool {
    a.seen_touch_ids
        .iter()
        .any(|id| b.seen_touch_ids.contains(id))
}
