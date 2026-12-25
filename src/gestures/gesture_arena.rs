// Copyright (c) Meta Platforms, Inc. and affiliates.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::gesture_recognizer::RecognizerId;
use super::pan_gesture_recognizer::PanGestureRecognizer;
use super::recognizer_internals::shares_touches;
use super::types::{
    GestureState, GestureTouch, PanGestureAxis, PanGestureEvent, PointerKind, TouchInput,
};

#[derive(Clone, Debug)]
pub(crate) struct ArenaBeganInput {
    pub input: TouchInput,
    pub pointer_kind: PointerKind,
    /// Hit path, innermost first.
    pub recognizers: Vec<RecognizerId>,
}

/// Drain one report at a time, dropping the arena borrow before invoking user code.
/// Processing pauses at transitions: a callback can stop/detach/feed input before
/// the remaining deliveries or the terminal recognizer's reset take place.
#[derive(Clone, Debug)]
pub(crate) enum ArenaReport {
    Transition {
        recognizer: RecognizerId,
        // The public factory exposes event values, not diagnostic transition tracing.
        #[cfg(test)]
        from: GestureState,
        #[cfg(test)]
        to: GestureState,
        event: Option<PanGestureEvent>,
    },
    Claim {
        recognizer: RecognizerId,
        touch_ids: Vec<i32>,
    },
    Release {
        touch_ids: Vec<i32>,
    },
    Idle,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputKind {
    Began,
    Moved,
    Ended,
    Cancelled,
    BrowserTookOver,
}

struct TouchRecord {
    touch: GestureTouch,
    participants: Vec<RecognizerId>,
    is_lifted: bool,
    is_claimed: bool,
}

enum Job {
    Begin(Vec<ArenaBeganInput>),
    Input(InputKind, Vec<TouchInput>),
    Cancel(InputKind, Vec<i32>, f64),
    Deliver {
        recognizer: RecognizerId,
        kind: InputKind,
        ids: Vec<i32>,
        time: f64,
    },
    RemoveTouches(RecognizerId, Vec<i32>),
    Recognized(RecognizerId),
    ReleaseClaim(RecognizerId, bool),
    Finish(InputKind, Vec<i32>),
    Detach(RecognizerId),
}

#[derive(Default)]
pub(crate) struct GestureArena {
    recognizers: BTreeMap<RecognizerId, PanGestureRecognizer>,
    records: BTreeMap<i32, TouchRecord>,
    active: Vec<RecognizerId>,
    next_id: u64,
    latest_time: Option<f64>,
    jobs: VecDeque<Job>,
    reports: VecDeque<ArenaReport>,
    frames: Vec<(InputKind, Vec<i32>)>,
}

impl GestureArena {
    pub(crate) fn attach(&mut self, axis: Option<PanGestureAxis>) -> RecognizerId {
        self.next_id += 1;
        let id = RecognizerId(self.next_id);
        self.recognizers.insert(id, PanGestureRecognizer::new(axis));
        id
    }

    pub(crate) fn recognizer(&self, id: RecognizerId) -> Option<&PanGestureRecognizer> {
        self.recognizers.get(&id)
    }

    pub(crate) fn is_claimed(&self, id: i32) -> bool {
        self.records
            .get(&id)
            .is_some_and(|record| record.is_claimed)
    }

    pub(crate) fn touch(&self, id: i32) -> Option<&GestureTouch> {
        self.records.get(&id).map(|record| &record.touch)
    }

    pub(crate) fn participants_of(&self, id: i32) -> &[RecognizerId] {
        self.records
            .get(&id)
            .map_or(&[], |record| record.participants.as_slice())
    }

    pub(crate) fn began(&mut self, inputs: Vec<ArenaBeganInput>) {
        self.jobs.push_front(Job::Begin(inputs));
    }

    pub(crate) fn moved(&mut self, inputs: Vec<TouchInput>) {
        self.jobs.push_front(Job::Input(InputKind::Moved, inputs));
    }

    pub(crate) fn ended(&mut self, inputs: Vec<TouchInput>) {
        self.jobs.push_front(Job::Input(InputKind::Ended, inputs));
    }

    pub(crate) fn cancelled(&mut self, ids: Vec<i32>, time: f64) {
        self.jobs
            .push_front(Job::Cancel(InputKind::Cancelled, ids, time));
    }

    pub(crate) fn browser_took_over(&mut self, ids: Vec<i32>, time: f64) {
        self.jobs
            .push_front(Job::Cancel(InputKind::BrowserTookOver, ids, time));
    }

    /// Also used by detach. Idle recognizers remain possible.
    pub(crate) fn stop(&mut self, id: RecognizerId) {
        let Some(recognizer) = self.recognizers.get(&id) else {
            return;
        };
        let next = if recognizer.state.is_active() {
            GestureState::Cancelled
        } else if recognizer.state == GestureState::Possible && !recognizer.touches.is_empty() {
            GestureState::Failed
        } else {
            return;
        };
        // Stops between events are entries too: nested callback input must not
        // reset this recognizer until its cancellation has returned.
        if self.frames.is_empty() {
            self.frames.push((InputKind::Cancelled, Vec::new()));
            self.jobs
                .push_front(Job::Finish(InputKind::Cancelled, Vec::new()));
        }
        self.apply(id, next);
    }

    pub(crate) fn detach(&mut self, id: RecognizerId) {
        if let Some(recognizer) = self.recognizers.get_mut(&id) {
            recognizer.is_enabled = false;
        }
        // A detach reentered from cancelled must not discard the participant
        // before that transition's release continuation has examined it.
        let after_release = self
            .jobs
            .iter()
            .position(|job| matches!(job, Job::ReleaseClaim(pending, _) if *pending == id));
        if let Some(index) = after_release {
            self.jobs.insert(index + 1, Job::Detach(id));
        } else {
            self.jobs.push_front(Job::Detach(id));
        }
        self.stop(id);
    }

    /// The host must fully drain this after every entry, including stop/detach.
    /// Nested drains are supported; reports contain values, never RefCell guards.
    pub(crate) fn next_report(&mut self) -> Option<ArenaReport> {
        loop {
            if let Some(report) = self.reports.pop_front() {
                return Some(report);
            }
            let job = self.jobs.pop_front()?;
            match job {
                Job::Begin(inputs) => self.begin_input(inputs),
                Job::Input(kind, inputs) => self.update_input(kind, inputs),
                Job::Cancel(kind, ids, time) => self.cancel_input(kind, ids, time),
                Job::Deliver {
                    recognizer,
                    kind,
                    ids,
                    time,
                } => self.deliver(recognizer, kind, ids, time),
                Job::RemoveTouches(id, ids) => {
                    if let Some(recognizer) = self.recognizers.get_mut(&id) {
                        recognizer.remove_touches(&ids);
                    }
                }
                Job::Recognized(id) => self.recognized(id),
                Job::ReleaseClaim(id, should_keep_moving) => {
                    self.release_claim(id, should_keep_moving);
                }
                Job::Finish(kind, ids) => self.finish(kind, &ids),
                Job::Detach(id) => {
                    self.recognizers.remove(&id);
                    self.active.retain(|other| *other != id);
                    for record in self.records.values_mut() {
                        record.participants.retain(|other| *other != id);
                    }
                    if self.frames.is_empty() {
                        self.settle();
                    }
                }
            }
        }
    }

    fn begin_input(&mut self, inputs: Vec<ArenaBeganInput>) {
        let mut added: BTreeMap<RecognizerId, Vec<i32>> = BTreeMap::new();
        let mut ids = Vec::new();
        for input in inputs {
            if !input.input.is_valid() || self.records.contains_key(&input.input.id) {
                continue;
            }
            let mut position = input.input;
            position.time = self.clamp_time(position.time);
            let id = position.id;
            let touch = GestureTouch {
                input: position,
                pointer_kind: input.pointer_kind,
                taken_by_browser: false,
            };
            let mut participants = Vec::new();
            for (depth, recognizer_id) in input.recognizers.iter().copied().enumerate() {
                if participants.contains(&recognizer_id)
                    || !self
                        .recognizers
                        .get(&recognizer_id)
                        .is_some_and(|recognizer| recognizer.wants_touch(&touch))
                {
                    continue;
                }
                participants.push(recognizer_id);
                if !self.active.contains(&recognizer_id) {
                    let outer = self.active.iter().position(|other| {
                        input
                            .recognizers
                            .iter()
                            .position(|candidate| candidate == other)
                            .is_some_and(|rank| rank > depth)
                    });
                    self.active
                        .insert(outer.unwrap_or(self.active.len()), recognizer_id);
                }
                added.entry(recognizer_id).or_default().push(id);
            }
            self.records.insert(
                id,
                TouchRecord {
                    touch,
                    participants,
                    is_lifted: false,
                    is_claimed: false,
                },
            );
            ids.push(id);
        }
        let time = self.latest_time.unwrap_or(0.0);
        let deliveries = self
            .active
            .iter()
            .filter_map(|id| added.remove(id).map(|ids| (*id, ids)))
            .collect();
        self.schedule(InputKind::Began, ids, deliveries, time);
    }

    fn update_input(&mut self, kind: InputKind, inputs: Vec<TouchInput>) {
        let mut ids = Vec::new();
        for mut input in inputs {
            if !input.is_valid()
                || self
                    .records
                    .get(&input.id)
                    .is_none_or(|record| record.is_lifted)
            {
                continue;
            }
            input.time = self.clamp_time(input.time);
            if let Some(record) = self.records.get_mut(&input.id) {
                let previous_time = record.touch.input.time;
                input.history.retain(|sample| {
                    sample.x.is_finite()
                        && sample.y.is_finite()
                        && sample.time > previous_time
                        && sample.time < input.time
                });
                ids.push(input.id);
                record.touch.input = input;
            }
        }
        let deliveries = self.active.iter().map(|id| (*id, ids.clone())).collect();
        self.schedule(kind, ids, deliveries, self.latest_time.unwrap_or(0.0));
    }

    fn cancel_input(&mut self, kind: InputKind, ids: Vec<i32>, time: f64) {
        if !time.is_finite() {
            return;
        }
        let time = self.clamp_time(time);
        let ids: Vec<_> = ids
            .into_iter()
            .filter(|id| {
                self.records.get(id).is_some_and(|record| {
                    !record.is_lifted
                        && (kind != InputKind::BrowserTookOver || !record.touch.taken_by_browser)
                })
            })
            .collect();
        if kind == InputKind::BrowserTookOver {
            for id in &ids {
                if let Some(record) = self.records.get_mut(id) {
                    record.touch.taken_by_browser = true;
                }
            }
        }
        let deliveries = self.active.iter().map(|id| (*id, ids.clone())).collect();
        self.schedule(kind, ids, deliveries, time);
    }

    fn schedule(
        &mut self,
        kind: InputKind,
        ids: Vec<i32>,
        deliveries: Vec<(RecognizerId, Vec<i32>)>,
        time: f64,
    ) {
        self.frames.push((kind, ids.clone()));
        self.jobs.push_front(Job::Finish(kind, ids));
        for (recognizer, ids) in deliveries.into_iter().rev() {
            self.jobs.push_front(Job::Deliver {
                recognizer,
                kind,
                ids,
                time,
            });
        }
    }

    fn deliver(&mut self, id: RecognizerId, kind: InputKind, ids: Vec<i32>, time: f64) {
        let touches: Vec<_> = ids
            .iter()
            .filter_map(|id| self.records.get(id).map(|record| record.touch.clone()))
            .collect();
        let Some(recognizer) = self.recognizers.get_mut(&id) else {
            return;
        };
        if kind == InputKind::Began {
            // A reentrant callback may have detached or stopped this participant.
            if recognizer.is_enabled && !recognizer.state.is_terminal() {
                recognizer.began(touches, time);
                if recognizer.state.is_active() {
                    // An active pan owns newly accepted contacts too. Reuse the
                    // normal claim path without reporting another begin.
                    self.jobs.push_front(Job::Recognized(id));
                }
            }
            return;
        }
        if !recognizer.update(&touches) {
            return;
        }
        let next = match kind {
            InputKind::Moved => recognizer.moved(time),
            InputKind::Ended => recognizer.ended(&ids, time),
            InputKind::Cancelled | InputKind::BrowserTookOver => {
                if recognizer.state.is_active() {
                    Some(GestureState::Cancelled)
                } else if recognizer.state == GestureState::Possible {
                    Some(GestureState::Failed)
                } else {
                    None
                }
            }
            InputKind::Began => None,
        };
        if kind != InputKind::Moved {
            self.jobs.push_front(Job::RemoveTouches(id, ids));
        }
        if let Some(next) = next {
            self.request_transition(id, next);
        }
    }

    fn request_transition(&mut self, id: RecognizerId, next: GestureState) {
        if next == GestureState::Began {
            let is_blocked = self.active.iter().any(|other_id| {
                if *other_id == id {
                    return false;
                }
                match (self.recognizers.get(&id), self.recognizers.get(other_id)) {
                    (Some(recognizer), Some(other)) => {
                        other.state.is_active() && shares_touches(recognizer, other)
                    }
                    _ => false,
                }
            });
            if is_blocked {
                self.apply(id, GestureState::Failed);
                return;
            }
            self.jobs.push_front(Job::Recognized(id));
        }
        self.apply(id, next);
    }

    fn recognized(&mut self, id: RecognizerId) {
        let Some(winner) = self.recognizers.get(&id) else {
            return;
        };
        if !winner.state.is_active() || !winner.is_enabled {
            return;
        }
        let losers: Vec<_> = self
            .active
            .iter()
            .copied()
            .filter(|other_id| {
                *other_id != id
                    && self.recognizers.get(other_id).is_some_and(|other| {
                        other.state == GestureState::Possible && shares_touches(winner, other)
                    })
            })
            .collect();
        let touch_ids: Vec<_> = winner.touches.iter().map(|touch| touch.input.id).collect();
        for loser in losers {
            self.apply(loser, GestureState::Failed);
        }
        let mut claimed = Vec::new();
        for id in touch_ids {
            if let Some(record) = self.records.get_mut(&id)
                && !record.is_lifted
                && !record.is_claimed
                && !record.touch.taken_by_browser
            {
                record.is_claimed = true;
                claimed.push(id);
            }
        }
        if !claimed.is_empty() {
            self.reports.push_back(ArenaReport::Claim {
                recognizer: id,
                touch_ids: claimed,
            });
        }
    }

    fn apply(&mut self, id: RecognizerId, next: GestureState) {
        let Some(recognizer) = self.recognizers.get_mut(&id) else {
            return;
        };
        #[cfg(test)]
        let from = recognizer.state;
        if !recognizer.apply(next) {
            return;
        }
        self.reports.push_back(ArenaReport::Transition {
            recognizer: id,
            #[cfg(test)]
            from,
            #[cfg(test)]
            to: next,
            event: recognizer.event(),
        });
        if matches!(next, GestureState::Failed | GestureState::Cancelled) {
            // As with recognition, release follows the transition callback.
            self.jobs
                .push_front(Job::ReleaseClaim(id, next == GestureState::Cancelled));
        }
    }

    fn release_claim(&mut self, id: RecognizerId, should_keep_moving: bool) {
        let keep: BTreeSet<_> = if should_keep_moving {
            self.frames
                .iter()
                .rev()
                .find(|(kind, _)| *kind == InputKind::Moved)
                .map(|(_, ids)| ids.iter().copied().collect())
                .unwrap_or_default()
        } else {
            BTreeSet::new()
        };
        let mut released = Vec::new();
        for (touch_id, record) in &mut self.records {
            if !record.is_claimed || keep.contains(touch_id) || !record.participants.contains(&id) {
                continue;
            }
            let is_owned = record.participants.iter().any(|other| {
                *other != id
                    && self.recognizers.get(other).is_some_and(|recognizer| {
                        recognizer.state.is_active()
                            && recognizer
                                .touches
                                .iter()
                                .any(|touch| touch.input.id == *touch_id)
                    })
            });
            if !is_owned {
                record.is_claimed = false;
                released.push(*touch_id);
            }
        }
        if !released.is_empty() {
            self.reports.push_back(ArenaReport::Release {
                touch_ids: released,
            });
        }
    }

    fn finish(&mut self, kind: InputKind, ids: &[i32]) {
        if matches!(kind, InputKind::Ended | InputKind::Cancelled) {
            for id in ids {
                if let Some(record) = self.records.get_mut(id) {
                    record.is_lifted = true;
                }
            }
        }
        self.frames.pop();
        if self.frames.is_empty() {
            self.settle();
        }
    }

    fn settle(&mut self) {
        let finished: Vec<_> = self
            .active
            .iter()
            .copied()
            .filter(|id| {
                self.recognizers
                    .get(id)
                    .is_some_and(|recognizer| recognizer.touches.is_empty())
            })
            .collect();
        for id in finished {
            self.active.retain(|other| *other != id);
            if let Some(recognizer) = self.recognizers.get_mut(&id) {
                let from = recognizer.state;
                recognizer.reset();
                if from != GestureState::Possible {
                    self.reports.push_back(ArenaReport::Transition {
                        recognizer: id,
                        #[cfg(test)]
                        from,
                        #[cfg(test)]
                        to: GestureState::Possible,
                        event: None,
                    });
                }
            }
        }
        let old_count = self.records.len();
        self.records.retain(|_, record| !record.is_lifted);
        if old_count > 0 && self.records.is_empty() {
            self.reports.push_back(ArenaReport::Idle);
        }
    }

    fn clamp_time(&mut self, time: f64) -> f64 {
        let time = self.latest_time.map_or(time, |latest| latest.max(time));
        self.latest_time = Some(time);
        time
    }
}
