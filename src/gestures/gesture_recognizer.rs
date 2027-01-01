// Copyright (c) Meta Platforms, Inc. and affiliates.

use super::types::GestureState;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct RecognizerId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct NativeTouchBehavior {
    pub pan_x: bool,
    pub pan_y: bool,
    pub pinch_zoom: bool,
}

pub(crate) fn is_transition_allowed(from: GestureState, to: GestureState) -> bool {
    match from {
        GestureState::Possible => matches!(to, GestureState::Began | GestureState::Failed),
        GestureState::Began | GestureState::Changed => matches!(
            to,
            GestureState::Changed | GestureState::Ended | GestureState::Cancelled
        ),
        GestureState::Ended | GestureState::Cancelled | GestureState::Failed => {
            to == GestureState::Possible
        }
    }
}
