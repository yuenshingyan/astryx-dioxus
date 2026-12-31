//! Application-owned animation commands with hook-owned DOM lifetime.

use dioxus::prelude::*;

use astryx_dioxus::{AnimatorOptions, AnimatorValues, STYLES, use_animator};

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let animator = use_animator();
    let mut is_visible = use_signal(|| true);
    let mut generation = use_signal(|| 0_u64);
    let mut message = use_signal(String::new);
    let animator = match animator {
        Ok(animator) => animator,
        Err(error) => return rsx! { p { role: "alert", "{error}" } },
    };
    let moving = animator.clone();
    let coasting = animator.clone();
    let resting = animator.clone();
    let stopping = animator.clone();
    let mounted = animator.clone();
    rsx! {
        document::Style { "{STYLES}" }
        main { "data-astryx-theme": "neutral", style: "padding:2rem",
            h1 { "Hook-owned animator" }
            p { "Animation commands do not render frames through component state. The hook follows the mounted surface and releases it when removed." }
            div { style: "display:flex;flex-wrap:wrap;gap:1rem",
                button {
                    r#type: "button",
                    onclick: move |_| {
                        let completion = moving.animate(
                            AnimatorValues { x: Some(120.0), rotate: Some(12.0), ..Default::default() },
                            AnimatorOptions::default(),
                        );
                        spawn(async move {
                            message.set(match completion.await {
                                Ok(()) => "Animation finished or interrupted".to_owned(),
                                Err(error) => error.to_string(),
                            });
                        });
                    },
                    "Animate"
                }
                button {
                    r#type: "button",
                    onclick: move |_| {
                        let completion = coasting.decay(AnimatorValues { x: Some(300.0), ..Default::default() });
                        spawn(async move {
                            message.set(match completion.await {
                                Ok(()) => "Coast finished or interrupted".to_owned(),
                                Err(error) => error.to_string(),
                            });
                        });
                    },
                    "Coast"
                }
                button {
                    r#type: "button",
                    onclick: move |_| {
                        if let Err(error) = resting.set(AnimatorValues {
                            x: Some(0.0), y: Some(0.0), rotate: Some(0.0),
                            scale: Some(1.0), opacity: Some(1.0),
                        }) {
                            message.set(error.to_string());
                        }
                    },
                    "Set to rest"
                }
                button {
                    r#type: "button",
                    onclick: move |_| {
                        if let Err(error) = stopping.stop() {
                            message.set(error.to_string());
                        }
                    },
                    "Stop"
                }
                button {
                    r#type: "button",
                    onclick: move |_| generation.set(generation().saturating_add(1)),
                    "Replace surface"
                }
                button {
                    r#type: "button", onclick: move |_| is_visible.toggle(),
                    "Show or hide surface"
                }
            }
            div { style: "min-height:12rem;padding:3rem;overflow:hidden",
                if is_visible() {
                    for key in [generation()] {
                        div {
                            key: "{key}",
                            onmounted: {
                                let mounted = mounted.clone();
                                move |event| {
                                    if let Err(error) = mounted.on_mounted(event) {
                                        message.set(error.to_string());
                                    }
                                }
                            },
                            style: "width:5rem;height:5rem;border:1px solid currentColor;border-radius:var(--radius-element);display:grid;place-items:center",
                            "Surface"
                        }
                    }
                }
            }
            p { role: "status", "{message}" }
            if let Some(error) = animator.lifecycle_error() {
                p { role: "alert", "{error}" }
            }
        }
    }
}
