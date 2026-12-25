// Copyright (c) Meta Platforms, Inc. and affiliates.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GestureState {
    Possible,
    Began,
    Changed,
    Ended,
    Cancelled,
    Failed,
}

impl GestureState {
    pub(crate) fn is_active(self) -> bool {
        matches!(self, Self::Began | Self::Changed)
    }

    pub(crate) fn is_terminal(self) -> bool {
        matches!(self, Self::Ended | Self::Cancelled | Self::Failed)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PointerKind {
    Touch,
    Mouse,
    Pen,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TouchSample {
    pub x: f64,
    pub y: f64,
    pub time: f64,
}

#[derive(Clone, Debug)]
pub(crate) struct TouchInput {
    pub id: i32,
    pub x: f64,
    pub y: f64,
    pub time: f64,
    pub history: Vec<TouchSample>,
}

impl TouchInput {
    pub(crate) fn is_valid(&self) -> bool {
        self.x.is_finite() && self.y.is_finite() && self.time.is_finite()
    }
}

#[derive(Clone, Debug)]
pub(crate) struct GestureTouch {
    pub input: TouchInput,
    pub pointer_kind: PointerKind,
    pub taken_by_browser: bool,
}
