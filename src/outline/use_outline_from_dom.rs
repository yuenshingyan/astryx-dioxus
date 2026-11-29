use dioxus::prelude::*;

use super::OutlineItem;

/// Read headings with existing IDs from the element identified by `container_ref`.
/// The browser updates the list when the article changes. Before mounting, the list is empty.
pub fn use_outline_from_dom(container_ref: Option<String>) -> Vec<OutlineItem> {
    let mut items = use_signal(Vec::<OutlineItem>::new);
    let mut controller = use_signal(|| None::<document::Eval>);
    let mut generation = use_signal(|| 0_u64);

    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });

    use_effect(use_reactive(&container_ref, move |container_ref| {
        let current = generation.peek().wrapping_add(1);
        generation.set(current);
        if let Some(eval) = controller.take() {
            let _ = eval.send(());
        }
        items.set(Vec::new());
        let Some(container_ref) = container_ref else {
            return;
        };
        let mut eval = document::eval(include_str!("use_outline_from_dom.js"));
        if eval.send(container_ref).is_err() {
            return;
        }
        controller.set(Some(eval));
        spawn(async move {
            while let Ok(headings) = eval.recv::<Vec<(String, String, u8)>>().await {
                if *generation.peek() != current {
                    break;
                }
                items.set(
                    headings
                        .into_iter()
                        .map(|(id, label, level)| OutlineItem { id, label, level })
                        .collect(),
                );
            }
        });
    }));

    items()
}
