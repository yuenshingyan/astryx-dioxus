use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;

const CONTROLLER: &str = concat!(
    include_str!("../utils/touch_queries.js"),
    "\n",
    include_str!("../motion/theme_timing.js"),
    "\n",
    include_str!("../hooks/use_action_group_tracking.js"),
    "\n",
    include_str!("use_alert_motion.js"),
);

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

pub(super) fn use_alert_motion(id: String, is_open: bool, is_inline: bool) -> AlertMotion {
    let mut media = use_signal(|| (false, false));
    let mut finished_cycle = use_signal(|| None::<u32>);
    let state = use_hook(|| Rc::new(Cell::new((Presentation::Hidden, 0_u32))));
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let mount = use_callback(move |_: MountedEvent| {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
        let mut eval = document::eval(CONTROLLER);
        let _ = eval.send(&id);
        controller.set(Some(eval));
        spawn(async move {
            while let Ok((is_touch, is_stacked, exit)) =
                eval.recv::<(bool, bool, Option<u32>)>().await
            {
                if let Some(cycle) = exit {
                    finished_cycle.set(Some(cycle));
                }
                if *media.peek() != (is_touch, is_stacked) {
                    media.set((is_touch, is_stacked));
                }
            }
        });
    });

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
