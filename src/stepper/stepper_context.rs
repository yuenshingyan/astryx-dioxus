use std::collections::HashMap;

use dioxus::prelude::*;

use super::component::StepperIndicatorPosition;
use super::step::StepPresentation;

#[derive(Clone, PartialEq)]
pub(super) struct Settings {
    pub active_step: usize,
    pub animated_from: Option<usize>,
    pub indicator_position: StepperIndicatorPosition,
    pub on_step_click: Option<EventHandler<usize>>,
}

#[derive(Clone, Copy)]
pub(super) struct StepperContext(pub Signal<Settings>);

#[derive(PartialEq)]
pub(super) struct Registration {
    pub index: usize,
    pub is_disabled: bool,
    pub presentation: StepPresentation,
}

#[derive(Clone, Copy)]
pub(super) struct StepperInternalContext {
    pub is_collapsed: Signal<bool>,
    pub steps: Signal<HashMap<ScopeId, Registration>>,
}

impl StepperInternalContext {
    pub fn register(mut self, owner: ScopeId, step: Registration) {
        if self.steps.peek().get(&owner) != Some(&step) {
            self.steps.write().insert(owner, step);
        }
    }

    pub fn unregister(mut self, owner: ScopeId) {
        if let Ok(mut steps) = self.steps.try_write() {
            steps.remove(&owner);
        }
    }

    pub fn adjacent(self, current: usize, is_next: bool) -> Option<usize> {
        let steps = self.steps.peek();
        let enabled = steps.values().filter(|step| !step.is_disabled);
        if is_next {
            enabled
                .map(|step| step.index)
                .filter(|&index| index > current)
                .min()
        } else {
            enabled
                .map(|step| step.index)
                .filter(|&index| index < current)
                .max()
        }
    }
}
