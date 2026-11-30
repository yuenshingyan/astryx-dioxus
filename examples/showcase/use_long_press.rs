use astryx_dioxus::{LongPressPoint, UseLongPressOptions, use_long_press};
use dioxus::prelude::*;

#[derive(Clone, Copy)]
enum DetailsOrigin {
    Point(LongPressPoint),
    Button,
}

#[component]
pub fn UseLongPressExamples() -> Element {
    let mut origin = use_signal(|| None::<DetailsOrigin>);
    let mut is_disabled = use_signal(|| false);
    let on_long_press = use_callback(move |point| origin.set(Some(DetailsOrigin::Point(point))));
    let press = use_long_press(UseLongPressOptions {
        disabled: is_disabled(),
        ..UseLongPressOptions::new(on_long_press)
    });
    let message = match origin() {
        Some(DetailsOrigin::Point(point)) => format!("Note details at ({}, {})", point.x, point.y),
        Some(DetailsOrigin::Button) => "Note details opened using the button".to_owned(),
        None => "Note details are closed".to_owned(),
    };

    rsx! {
        section { id: "use-long-press-examples",
            h2 { "useLongPress" }
            p { "Touch and hold or right-click the note. You can also use the Show note details button." }
            div {
                id: "long-press-note",
                style: "padding: var(--spacing-4); border: 1px solid var(--color-border-emphasized);",
                oncontextmenu: move |event| {
                    event.prevent_default();
                    let point = event.client_coordinates();
                    origin.set(Some(DetailsOrigin::Point(LongPressPoint { x: point.x, y: point.y })));
                },
                ..press.attributes(),
                "Quarterly report"
            }
            button {
                r#type: "button",
                onclick: move |_| origin.set(Some(DetailsOrigin::Button)),
                "Show note details"
            }
            label {
                input {
                    r#type: "checkbox",
                    checked: is_disabled(),
                    onchange: move |event| is_disabled.set(event.checked()),
                }
                "Disable touch and hold"
            }
            if let Some(DetailsOrigin::Point(point)) = origin() {
                span {
                    "aria-hidden": "true",
                    style: "position:fixed; pointer-events:none; left:{point.x}px; top:{point.y}px;",
                    "📍"
                }
            }
            output { "{message}" }
        }
    }
}
