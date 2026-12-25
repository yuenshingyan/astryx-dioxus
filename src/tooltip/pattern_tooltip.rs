// Private example integration; Tooltip and press feedback retain their owners.
use dioxus::prelude::*;

use crate::hooks::use_press_feedback::{PressFeedbackConfig, use_press_feedback};

pub(crate) fn use_pattern_tooltip(id: String, name: String) -> EventHandler<MountedEvent> {
    use_press_feedback(PressFeedbackConfig {
        id,
        label: name.clone(),
        tooltip: Some(name),
        is_icon_only: false,
        is_loading: false,
        is_disabled: false,
    })
}
