use dioxus::events::{onclick, onkeydown};
use dioxus::prelude::*;

use astryx_dioxus::{Card, INTERACTION_OVERLAY_CSS, SizeValue, SpacingStep, use_press_feedback};

#[component]
pub fn UsePressFeedbackExamples() -> Element {
    let press = use_press_feedback();
    let mut is_face_up = use_signal(|| true);
    let is_face_up_now = is_face_up();

    // Card forwards these attributes to its paint-owning root.
    let mut attributes = press.attributes;
    attributes.extend([
        onclick(move |_: MouseEvent| is_face_up.toggle()),
        onkeydown(move |event: KeyboardEvent| {
            if event.key() == Key::Enter
                || matches!(event.key(), Key::Character(ref key) if key == " ")
            {
                event.prevent_default();
                is_face_up.toggle();
            }
        }),
    ]);

    rsx! {
        section { id: "use-press-feedback-examples",
            h2 { "usePressFeedback — Pressable Card" }
            p { "Press and hold the card to see the press; tap, click, Enter or Space to flip it." }
            style { dangerous_inner_html: INTERACTION_OVERLAY_CSS }
            style {
                ".astryx-press-feedback-demo__card:focus-visible {{
                    outline: var(--focus-outline-width) var(--focus-outline-style) var(--focus-outline-color);
                    outline-offset: var(--focus-outline-offset);
                }}"
            }
            Card {
                class: "astryx-press-feedback-demo__card astryx-interaction-overlay--background-image",
                style: "cursor:pointer; text-align:center;",
                width: SizeValue::from(120),
                padding: SpacingStep::One,
                onmounted: press.on_mounted,
                role: "button",
                tabindex: "0",
                "aria-label": "Flip card",
                "aria-pressed": if is_face_up_now { "false" } else { "true" },
                attributes,
                span { "aria-hidden": "true", style: "display:grid;place-items:center;aspect-ratio:2 / 3;",
                    if is_face_up_now {
                        span { style: "font-size: 2rem; color: var(--color-text-error);", "Q ♥" }
                    } else {
                        span { style: "font-size: 2rem;", "◆" }
                    }
                }
            }
        }
    }
}
