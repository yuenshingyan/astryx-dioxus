use dioxus::prelude::*;

pub(crate) fn use_scrollable_area(
    id: String,
    config: (&'static str, bool, bool),
) -> EventHandler<MountedEvent> {
    use_scrollable_area_controller(id, config, None)
}

pub(crate) fn use_named_scrollable_area(
    id: String,
    config: (&'static str, bool, bool),
    label: String,
) -> EventHandler<MountedEvent> {
    use_scrollable_area_controller(id, config, Some(label))
}

fn use_scrollable_area_controller(
    id: String,
    config: (&'static str, bool, bool),
    label: Option<String>,
) -> EventHandler<MountedEvent> {
    let mut controller = use_signal(|| None::<document::Eval>);
    let config = (config, label);
    use_effect(use_reactive(&config, move |config| {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(config);
        }
    }));
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(false);
        }
    });
    EventHandler::new(move |_| {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(false);
        }
        let eval = document::eval(include_str!("use_scrollable_area.js"));
        let _ = eval.send((&id, &config));
        controller.set(Some(eval));
    })
}
