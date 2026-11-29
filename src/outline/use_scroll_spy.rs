use dioxus::core::current_scope_id;
use dioxus::prelude::*;

pub(super) fn use_scroll_spy(ids: Vec<String>) -> (Option<String>, Option<usize>) {
    let scope = current_scope_id().0;
    let mut active = use_signal(|| None::<String>);
    let mut controller = use_signal(|| None::<document::Eval>);
    let mut generation = use_signal(|| 0_u64);

    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });

    use_effect(use_reactive(&ids, move |ids| {
        let current = generation.peek().wrapping_add(1);
        generation.set(current);
        if let Some(eval) = controller.take() {
            let _ = eval.send(());
        }
        if ids.is_empty() {
            active.set(None);
            return;
        }

        let mut eval = document::eval(concat!(
            include_str!("../utils/scrolling_ancestor.js"),
            "\n",
            include_str!("scroll_spy.js"),
        ));
        if eval.send((scope, ids)).is_err() {
            return;
        }
        controller.set(Some(eval));
        spawn(async move {
            while let Ok(next) = eval.recv::<String>().await {
                if *generation.peek() != current {
                    break;
                }
                if active.peek().as_ref() != Some(&next) {
                    active.set(Some(next));
                }
            }
        });
    }));

    let active = active.read();
    let resolved = active
        .as_ref()
        .filter(|id| ids.contains(id))
        .or_else(|| ids.first())
        .cloned();
    (resolved, (!ids.is_empty()).then_some(scope))
}
