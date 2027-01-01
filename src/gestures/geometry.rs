// Copyright (c) Meta Platforms, Inc. and affiliates.

use super::types::{GestureTouch, Point};

pub(crate) fn centroid<'a>(touches: impl Iterator<Item = &'a GestureTouch>) -> Point {
    let (sum, count) = touches.fold((Point::default(), 0_usize), |(sum, count), touch| {
        (
            Point {
                x: sum.x + touch.input.x,
                y: sum.y + touch.input.y,
            },
            count + 1,
        )
    });
    if count == 0 {
        return Point::default();
    }
    Point {
        x: sum.x / count as f64,
        y: sum.y / count as f64,
    }
}
