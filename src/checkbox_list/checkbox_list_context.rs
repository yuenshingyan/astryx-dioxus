use dioxus::prelude::*;

use super::component::CheckboxListChangeAction;
use crate::ListDensity;

#[derive(Clone, PartialEq)]
pub(super) struct CheckboxListSettings {
    pub(super) value: Option<Vec<String>>,
    pub(super) on_change: Option<EventHandler<Vec<String>>>,
    pub(super) change_action: Option<CheckboxListChangeAction>,
    pub(super) density: ListDensity,
    pub(super) is_disabled: bool,
    pub(super) disabled_reason_id: Option<String>,
    pub(super) is_read_only: bool,
    pub(super) is_invalid: bool,
}

#[derive(Clone, Copy)]
pub(super) struct CheckboxListContext {
    pub(super) settings: Signal<CheckboxListSettings>,
    pub(super) pending: Signal<Option<PendingChanges>>,
    pub(super) on_toggle: EventHandler<(String, bool)>,
}

pub(super) struct PendingChanges {
    pub(super) value: Vec<String>,
    pub(super) identities: Vec<String>,
}

pub(super) fn use_checkbox_list_context(settings: CheckboxListSettings) {
    let mut current = use_signal(|| settings.clone());
    if *current.peek() != settings {
        current.set(settings);
    }
    let mut pending = use_signal(|| None::<PendingChanges>);
    let on_toggle = use_callback(move |(identity, is_checked): (String, bool)| {
        let CheckboxListSettings {
            value: Some(value),
            on_change,
            change_action,
            is_disabled: false,
            is_read_only: false,
            ..
        } = current.peek().clone()
        else {
            return;
        };
        let mut next = {
            let pending = pending.peek();
            match pending.as_ref() {
                Some(changes) if changes.identities.contains(&identity) => return,
                Some(changes) => changes.value.clone(),
                None => value,
            }
        };
        if is_checked && !next.contains(&identity) {
            next.push(identity.clone());
        } else if !is_checked {
            next.retain(|value| value != &identity);
        }
        if let Some(handler) = on_change {
            handler.call(next.clone());
        }
        if let Some(action) = change_action {
            {
                let mut pending = pending.write();
                let changes = pending.get_or_insert_with(|| PendingChanges {
                    value: Vec::new(),
                    identities: Vec::new(),
                });
                changes.value = next.clone();
                changes.identities.push(identity.clone());
            }
            let future = action.call(next);
            spawn(async move {
                future.await;
                let mut pending = pending.write();
                if let Some(changes) = pending.as_mut() {
                    changes.identities.retain(|value| value != &identity);
                    if changes.identities.is_empty() {
                        *pending = None;
                    }
                }
            });
        }
    });
    use_context_provider(|| CheckboxListContext {
        settings: current,
        pending,
        on_toggle,
    });
}
