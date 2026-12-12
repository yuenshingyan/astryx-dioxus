use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Carousel, CarouselSlide, ChatComposer,
    ChatComposerDrawer, Icon, IconButton, IconSize, ProgressBar, ProgressBarState, RadioList,
    RadioListItem, Thumbnail, ThumbnailRemoveVisibility, Token,
};

const FILES: [&str; 6] = [
    "design-spec.pdf",
    "api-schema.json",
    "screenshot.png",
    "meeting-notes.md",
    "test-results.csv",
    "deploy-log.txt",
];
const PREVIEWS: [(Asset, &str, &str); 5] = [
    (
        asset!("/tests/fixtures/thumbnail/misty_valley.png"),
        "Misty valley",
        "valley.jpg",
    ),
    (
        asset!("/tests/fixtures/thumbnail/snowy_peaks.png"),
        "Snowy mountain peaks",
        "mountain.jpg",
    ),
    (
        asset!("/examples/showcase/lightbox_assets/building.jpg"),
        "Building facade",
        "building.jpg",
    ),
    (
        asset!("/tests/fixtures/thumbnail/golden_sunset.png"),
        "Golden sunset",
        "sunset.jpg",
    ),
    (
        asset!("/tests/fixtures/thumbnail/night_forest.png"),
        "Forest at night",
        "forest.jpg",
    ),
];

#[component]
pub(super) fn ChatComposerDrawerExamples() -> Element {
    rsx! {
        section { id: "chat-composer-drawer-examples",
            h2 { "ChatComposerDrawer" }
            div { style: "inline-size:450px;max-inline-size:100%",
                FileDrawer { example: FileDrawerExample::Showcase }
                h3 { "ChatComposerDrawer — Attachments" }
                AttachmentDrawer {}
                h3 { "ChatComposerDrawer — Collapsible" }
                FileDrawer { example: FileDrawerExample::Collapsible }
                h3 { "ChatComposerDrawer — Feedback" }
                FeedbackDrawer {}
                h3 { "ChatComposerDrawer — With Progress" }
                FileDrawer { example: FileDrawerExample::WithProgress }
                h3 { "Controlled disclosure with a custom summary" }
                ControlledDrawer {}
            }
        }
    }
}

#[component]
fn AttachmentDrawer() -> Element {
    let mut images = use_signal(|| [true; PREVIEWS.len()]);
    let files = use_signal(|| vec!["quarterly-report.pdf", "budget-forecast.xlsx"]);
    let slides = PREVIEWS
        .into_iter()
        .enumerate()
        .filter(|(index, _)| images.read()[*index])
        .map(|(index, (asset, alt, label))| CarouselSlide {
            key: label.to_owned(),
            content: rsx! {
                Thumbnail { src: asset.to_string(), alt, label, style: "width:84px",
                    show_remove_on: ThumbnailRemoveVisibility::Always,
                    on_remove: move |_| images.write()[index] = false,
                }
            },
        })
        .collect::<Vec<_>>();
    rsx! {
        ChatComposer { on_submit: |_| {},
            drawer: rsx! {
                ChatComposerDrawer { id: "chat-drawer-attachments",
                    div { style: "display:grid;gap:var(--spacing-2);inline-size:100%;min-inline-size:0",
                        if !slides.is_empty() {
                            Carousel { label: "Image attachments", slides }
                        }
                        div { style: "display:flex;flex-wrap:wrap;gap:var(--spacing-1)", FileTokens { files } }
                    }
                }
            },
        }
    }
}

#[component]
fn FileTokens(files: Signal<Vec<&'static str>>) -> Element {
    let mut files = files;
    rsx! {
        for &file in files.read().iter() {
            Token { key: "{file}", label: file, remove_label: format!("Remove {file}"),
                on_remove: move |_| files.write().retain(|name| *name != file),
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum FileDrawerExample {
    Showcase,
    Collapsible,
    WithProgress,
}

#[component]
fn FileDrawer(example: FileDrawerExample) -> Element {
    let (id, label, initial_count) = match example {
        FileDrawerExample::Showcase => ("chat-drawer-showcase", "Attachments", 4),
        FileDrawerExample::Collapsible => ("chat-drawer-collapsible", "Files", 6),
        FileDrawerExample::WithProgress => ("chat-drawer-progress", "Attachments", 3),
    };
    let mut files = use_signal(|| FILES[..initial_count].to_vec());
    let mut status = use_signal(|| "");
    let mut collapse_requests = use_signal(Vec::<bool>::new);
    let has_header = example != FileDrawerExample::Collapsible;
    let has_progress = example == FileDrawerExample::WithProgress;
    let style = if example == FileDrawerExample::Showcase {
        "border:var(--border-width) solid var(--color-border)"
    } else {
        ""
    };
    let count = files.read().len() as u32;
    rsx! {
        div { id,
            ChatComposer { on_submit: |_| {},
                drawer: rsx! {
                    ChatComposerDrawer { count, label, style,
                        on_collapsed_change: move |next| collapse_requests.write().push(next),
                        FileTokens { files }
                    }
                },
                header_actions: has_header.then(|| rsx! {
                    if has_progress {
                        IconButton { label: "Mention", variant: ButtonVariant::Ghost, size: ButtonSize::Small,
                            icon: rsx! { Icon { size: IconSize::Small, icon: rsx! {
                                svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5",
                                    circle { cx: "12", cy: "12", r: "4" }
                                    path { d: "M16 8v6a2 2 0 0 0 4 0v-2a8 8 0 1 0-3 6.25" }
                                }
                            } } },
                            onclick: move |_| status.set("Demo: a mention picker would open here."),
                        }
                    }
                    IconButton { label: "Attach", variant: ButtonVariant::Ghost, size: ButtonSize::Small,
                        icon: rsx! { Icon { size: IconSize::Small, icon: rsx! {
                            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round",
                                path { d: "m8 13 7-7a2.5 2.5 0 0 1 3.5 3.5l-9 9a4 4 0 0 1-5.7-5.7l10-10" }
                            }
                        } } },
                        onclick: move |_| {
                            if let Some(file) = FILES[..initial_count].iter().find(|name| !files.read().contains(name)).copied() {
                                files.write().push(file);
                                status.set("File restored.");
                            } else {
                                status.set("Remove a sample file to attach it again.");
                            }
                        },
                    }
                }),
                header_context: has_progress.then(|| rsx! {
                    ProgressBar { label: "Context usage", is_label_hidden: true,
                        state: ProgressBarState::value(42.0), style: "inline-size:7rem",
                    }
                }),
            }
            if has_header {
                output { "{status}" }
            } else {
                output { id: "chat-drawer-uncontrolled-requests", "{collapse_requests:?}" }
            }
        }
    }
}

#[component]
fn FeedbackDrawer() -> Element {
    let mut answer = use_signal(String::new);
    let mut submitted = use_signal(String::new);
    rsx! {
        div { id: "chat-drawer-feedback",
            ChatComposer { on_submit: move |_| submitted.set(answer()),
                drawer: rsx! {
                    ChatComposerDrawer { count: 1, label: "User feedback requested",
                        div { style: "inline-size:100%",
                            RadioList { label: "Do you want to proceed?", value: answer(), on_change: move |next| answer.set(next),
                                for (letter, text) in [
                                    ("A", "Yes"),
                                    ("B", "Yes, and don’t ask again for `git add` commands"),
                                    ("C", "No, and tell me what to do differently"),
                                ] {
                                    RadioListItem { key: "{letter}", value: letter.to_owned(),
                                        label: rsx! {
                                            span { style: "display:inline-flex;align-items:center;gap:var(--spacing-1)",
                                                Badge { label: letter, variant: if answer.read().as_str() == letter { BadgeVariant::INFO } else { BadgeVariant::NEUTRAL } }
                                                span { "{text}" }
                                            }
                                        },
                                    }
                                }
                            }
                        }
                    }
                },
            }
            if !submitted.read().is_empty() {
                output { "Answer submitted: {submitted}" }
            }
        }
    }
}

#[component]
fn ControlledDrawer() -> Element {
    let mut is_collapsed = use_signal(|| true);
    let mut request = use_signal(|| None::<bool>);
    let mut collapse_requests = use_signal(Vec::<bool>::new);
    rsx! {
        div { id: "chat-drawer-controlled",
            ChatComposer { on_submit: |_| {},
                drawer: rsx! {
                    ChatComposerDrawer { count: 1, label: "Context", is_collapsed: is_collapsed(),
                        on_collapsed_change: move |next| {
                            collapse_requests.write().push(next);
                            request.set(Some(next));
                        },
                        // Deliberately use a focusable node to exercise the presentation-only boundary.
                        collapsed_summary: rsx! {
                            button { r#type: "button", style: "font:inherit;color:inherit;background:none;border:0;padding:0",
                                "Project context ready"
                            }
                        },
                        p { "Context: onboarding notes" }
                    }
                },
                footer_actions: rsx! {
                    output { id: "chat-drawer-controlled-requests", "{collapse_requests:?}" }
                    Button { id: "apply-chat-drawer-request", label: "Apply drawer request",
                        is_disabled: request.read().is_none(), onclick: move |_| {
                        if let Some(next) = request.write().take() {
                            is_collapsed.set(next);
                        }
                    } }
                },
            }
        }
    }
}
