use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;

#[cfg(target_arch = "wasm32")]
mod browser;

#[derive(Clone, Copy)]
enum Presentation {
    Hidden,
    Open,
    Leaving,
}

pub(super) struct AlertMotion {
    pub is_presented: bool,
    pub is_stacked: bool,
    pub cycle: u32,
    pub mount: EventHandler<MountedEvent>,
}

pub(super) fn use_alert_motion(_id: String, is_open: bool, is_inline: bool) -> AlertMotion {
    let media = use_signal(|| (false, false));
    let finished_cycle = use_signal(|| None::<u32>);
    let state = use_hook(|| Rc::new(Cell::new((Presentation::Hidden, 0_u32))));
    #[cfg(target_arch = "wasm32")]
    let mount = browser::use_motion(media, finished_cycle);
    #[cfg(not(target_arch = "wasm32"))]
    let mount = EventHandler::new(|_| {});

    // Keep the native modal (and its focus trap) open until the current touch
    // exit finishes. A stale completion cannot close a reopened alert.
    let (is_touch, is_stacked) = media();
    let (previous, mut cycle) = state.get();
    let completed = finished_cycle();
    let presentation = if is_open {
        if !matches!(previous, Presentation::Open) {
            cycle = cycle.wrapping_add(1);
        }
        Presentation::Open
    } else if !is_inline
        && is_touch
        && !matches!(previous, Presentation::Hidden)
        && completed != Some(cycle)
    {
        Presentation::Leaving
    } else {
        Presentation::Hidden
    };
    state.set((presentation, cycle));

    AlertMotion {
        is_presented: !matches!(presentation, Presentation::Hidden),
        is_stacked,
        cycle,
        mount,
    }
}
