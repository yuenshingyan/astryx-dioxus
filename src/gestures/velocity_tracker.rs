// Copyright (c) Meta Platforms, Inc. and affiliates.

use crate::motion::uikit::gestures::{VELOCITY_CURRENT_WEIGHT, VELOCITY_STILLNESS_MS};

use super::types::{Point, TouchSample};

#[derive(Default)]
pub(crate) struct VelocityTracker {
    newest: Option<TouchSample>,
    moved: Vec<TouchSample>,
    moves: usize,
    pan: Point,
}

impl VelocityTracker {
    pub(crate) fn add(&mut self, position: Point, time: f64) {
        if self.newest.is_some_and(|sample| time < sample.time) {
            return;
        }
        let sample = TouchSample {
            x: position.x,
            y: position.y,
            time,
        };
        self.newest = Some(sample);
        if let Some(last) = self.moved.last_mut() {
            if last.x == sample.x && last.y == sample.y {
                return;
            }
            if time == last.time {
                *last = sample;
            } else {
                self.moved.push(sample);
                self.moves += 1;
            }
        } else {
            self.moved.push(sample);
        }
        if self.moved.len() > 3 {
            self.moved.remove(0);
        }
        self.pan = match self.moved.as_slice() {
            [a, b] => pair_velocity(*a, *b),
            [a, b, c] => {
                let previous = pair_velocity(*a, *b);
                let current = pair_velocity(*b, *c);
                Point {
                    x: VELOCITY_CURRENT_WEIGHT * current.x
                        + (1.0 - VELOCITY_CURRENT_WEIGHT) * previous.x,
                    y: VELOCITY_CURRENT_WEIGHT * current.y
                        + (1.0 - VELOCITY_CURRENT_WEIGHT) * previous.y,
                }
            }
            _ => Point::default(),
        };
    }

    pub(crate) fn velocity(&self, release_time: Option<f64>) -> Point {
        if let Some(time) = release_time
            && (self.moves < 2
                || self
                    .moved
                    .last()
                    .is_none_or(|sample| time - sample.time > VELOCITY_STILLNESS_MS))
        {
            return Point::default();
        }
        self.pan
    }
}

fn pair_velocity(start: TouchSample, end: TouchSample) -> Point {
    let dt = end.time - start.time;
    if dt <= 0.0 {
        return Point::default();
    }
    Point {
        x: (end.x - start.x) / dt * 1000.0,
        y: (end.y - start.y) / dt * 1000.0,
    }
}
