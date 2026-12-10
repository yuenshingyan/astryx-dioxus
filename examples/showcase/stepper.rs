use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, BadgeVariant, Banner, BannerStatus, Button, ButtonVariant, Card, CardVariant,
    SpacingStep, Step, StepIndicatorPreset, StepStatus, Stepper, StepperCollapsedVariant,
    StepperDensity, StepperHorizontalOptions, StepperIndicatorPosition, StepperOrientation,
    TextInput,
};

#[component]
pub(super) fn StepperExamples() -> Element {
    let mut active = use_signal(|| 2_usize);
    rsx! {
        section { id: "stepper-examples",
            h2 { "Stepper" }
            StepperShowcase {}
            StepperCustomContent {}
            StepperIndicatorModes {}
            StepperOnTrackHorizontal {}
            StepperOnTrackVertical {}
            StepperStatus {}
            StepperWidthResponsiveCollapse {}
            StepperClosureStates {}
            h3 { "Navigation states" }
            div { style: "max-width:640px",
                Stepper { label: "Checkout progress", active_step: active(), on_step_click: move |next| active.set(next),
                    Step { step: 0_usize, label: "Cart" }
                    Step { step: 1_usize, label: "Shipping", is_disabled: true }
                    Step { step: 2_usize, label: "Payment" }
                    Step { step: 3_usize, label: "Review", is_optional: true }
                    Step { step: 4_usize, label: "Confirm", is_disabled: true }
                }
            }
        }
    }
}

#[component]
fn StepperShowcase() -> Element {
    let mut active = use_signal(|| 2_usize);
    rsx! {
        h3 { "Stepper — Checkout Progress" }
        div { style: "width:100%; max-width:640px",
            Stepper { active_step: active(), on_step_click: move |next| active.set(next),
                Step { step: 0_usize, label: "Cart" }
                Step { step: 1_usize, label: "Shipping" }
                Step { step: 2_usize, label: "Payment" }
                Step { step: 3_usize, label: "Review" }
                Step { step: 4_usize, label: "Confirm" }
            }
        }
    }
}

#[component]
fn StepperCustomContent() -> Element {
    let mut active = use_signal(|| 0_usize);
    let mut project = use_signal(String::new);
    let mut repository = use_signal(String::new);
    rsx! {
        h3 { "Stepper — Custom Content" }
        div { style: "width:100%;max-width:680px",
            Stepper { active_step: active(), orientation: StepperOrientation::Vertical,
                on_step_click: move |next| active.set(next),
                Step { step: 0_usize, label: "Project details", description: "Name it and point us at the source",
                    indicator: StepIndicatorPreset::Number,
                    if active() == 0 {
                        div { style: "display:flex;flex-wrap:wrap;gap:12px;margin-bottom:12px",
                            TextInput { label: "Project name", placeholder: "My awesome project", value: project(),
                                on_change: move |value| project.set(value), }
                            TextInput { label: "Repository URL", placeholder: "https://github.com/...", value: repository(),
                                on_change: move |value| repository.set(value), }
                        }
                        Button { label: "Continue", variant: ButtonVariant::Primary, onclick: move |_| active.set(1) }
                    }
                }
                Step { step: 1_usize, label: "Review the build", description: "What we detected from your default branch",
                    indicator: StepIndicatorPreset::Number,
                    if active() == 1 {
                        Card { variant: CardVariant::MUTED, padding: SpacingStep::Three,
                            div { style: "display:flex;align-items:center;gap:8px", "Next.js 15"
                                Badge { variant: BadgeVariant::SUCCESS, label: "Detected" }
                            }
                            div { "Build command " code { "next build" } " · Output " code { ".next" } " · Node 20" }
                        }
                        div { style: "display:flex;gap:8px;margin-top:12px",
                            Button { label: "Back", variant: ButtonVariant::Secondary, onclick: move |_| active.set(0) }
                            Button { label: "Looks right", variant: ButtonVariant::Primary, onclick: move |_| active.set(2) }
                        }
                    }
                }
                Step { step: 2_usize, label: "Deploy", description: "Ships to production",
                    indicator: StepIndicatorPreset::Number,
                    if active() == 2 {
                        Banner { status: BannerStatus::INFO, title: "First deploy takes a few minutes",
                            description: rsx! { "Later deploys reuse the build cache and finish in under a minute." }, }
                        div { style: "display:flex;gap:8px;margin-top:12px",
                            Button { label: "Back", variant: ButtonVariant::Secondary, onclick: move |_| active.set(1) }
                            Button { label: "Deploy now", variant: ButtonVariant::Primary, onclick: move |_| active.set(3) }
                        }
                    }
                }
                Step { step: 3_usize, label: "Live", indicator: StepIndicatorPreset::Number }
            }
        }
    }
}

#[component]
fn StepperIndicatorModes() -> Element {
    let mut active = use_signal(|| 2_usize);
    let paths = [
        "M8 11V7m0-2v-.1M14 8a6 6 0 1 1-12 0 6 6 0 0 1 12 0Z",
        "m10 10 4 4M11 6.5a4.5 4.5 0 1 1-9 0 4.5 4.5 0 0 1 9 0Z",
        "M9 3a4 4 0 0 0-5 5l-2 3 3 3 3-3a4 4 0 0 0 5-5l-3 2-2-2Z",
        "m3 8 3 3 7-7",
    ];
    rsx! {
        h3 { "Stepper — Indicator Modes" }
        div { style: "display:flex;gap:48px;flex-wrap:wrap",
            for (title, preset, has_custom) in [
                ("None", StepIndicatorPreset::None, false),
                ("Auto", StepIndicatorPreset::Auto, false),
                ("Number", StepIndicatorPreset::Number, false),
                ("Custom icon", StepIndicatorPreset::Auto, true),
            ] {
                div { key: "{title}", style: "max-width:220px",
                    strong { "{title}" }
                    Stepper { label: title, active_step: active(), orientation: StepperOrientation::Vertical,
                        on_step_click: move |next| active.set(next),
                        for (index, label) in ["Account", "Profile", "Settings", "Review"].into_iter().enumerate() {
                            Step { key: "{label}", step: index, label, indicator: preset,
                                custom_indicator: has_custom.then(|| indicator_glyph(paths[index])), }
                        }
                    }
                }
            }
        }
    }
}

fn indicator_glyph(path: &'static str) -> Element {
    rsx! {
        svg { view_box: "0 0 16 16", fill: "none",
            path { d: path, stroke: "currentColor", stroke_width: "1.5", stroke_linecap: "round", stroke_linejoin: "round" }
        }
    }
}

#[component]
fn StepperOnTrackHorizontal() -> Element {
    let mut active = use_signal(|| 2_usize);
    rsx! {
        h3 { "Stepper — On-Track Horizontal" }
        div { style: "width:100%;max-width:560px",
            Stepper { active_step: active(), indicator_position: StepperIndicatorPosition::OnTrack,
                on_step_click: move |next| active.set(next),
                for (index, label) in ["Workspace", "Team", "Integrations", "Import", "Launch"].into_iter().enumerate() {
                    Step { key: "{label}", step: index, label, indicator: StepIndicatorPreset::Number }
                }
            }
        }
    }
}

#[component]
fn StepperOnTrackVertical() -> Element {
    let mut active = use_signal(|| 2_usize);
    rsx! {
        h3 { "Stepper — On-Track Vertical" }
        div { style: "width:100%;max-width:400px",
            Stepper { active_step: active(), orientation: StepperOrientation::Vertical,
                indicator_position: StepperIndicatorPosition::OnTrack, on_step_click: move |next| active.set(next),
                Step { step: 0_usize, label: "Create workspace", description: "Name and configure your workspace" }
                Step { step: 1_usize, label: "Invite team members", description: "Add collaborators by email" }
                Step { step: 2_usize, label: "Set up integrations", description: "Connect Slack, GitHub, Jira" }
                Step { step: 3_usize, label: "Import data", description: "Bring in existing projects" }
                Step { step: 4_usize, label: "Launch", description: "Go live with your team" }
            }
        }
    }
}

#[component]
fn StepperStatus() -> Element {
    let mut active = use_signal(|| 3_usize);
    rsx! {
        h3 { "Stepper — Validation Status" }
        div { style: "width:100%;max-width:400px",
            Stepper { active_step: active(), orientation: StepperOrientation::Vertical,
                on_step_click: move |next| active.set(next),
                Step { step: 0_usize, label: "Email verified", description: "you@example.com", status: StepStatus::Success }
                Step { step: 1_usize, label: "Phone verified", description: "+1 (555) 012-3456", status: StepStatus::Success }
                Step { step: 2_usize, label: "Identity document", description: "Passport upload failed", status: StepStatus::Error }
                Step { step: 3_usize, label: "Address verification", description: "Pending review", status: StepStatus::Accent }
                Step { step: 4_usize, label: "Background check", description: "Skipped", is_optional: true }
                Step { step: 5_usize, label: "Account activated" }
            }
        }
    }
}

#[component]
fn StepperWidthResponsiveCollapse() -> Element {
    let mut active = use_signal(|| 1_usize);
    rsx! {
        h3 { "Stepper — Horizontal Narrow Collapsed" }
        div { style: "width:100%;max-width:320px",
            Stepper { active_step: active(), on_step_click: move |next| active.set(next),
                Step { step: 0_usize, label: "Cart" }
                Step { step: 1_usize, label: "Shipping", description: "Where it goes" }
                Step { step: 2_usize, label: "Delivery" }
                Step { step: 3_usize, label: "Payment" }
            }
        }
    }
}

#[component]
fn StepperClosureStates() -> Element {
    let mut requested = use_signal(|| 1_usize);
    rsx! {
        h3 { "Stepper — Collapse variants" }
        p { id: "stepper-closure-request", "Requested step: {requested}" }
        div { id: "stepper-closure-states",
            for (variant_name, variant) in [
                ("controls", StepperCollapsedVariant::WithLabelAndControls),
                ("label", StepperCollapsedVariant::WithLabel),
                ("hidden", StepperCollapsedVariant::HiddenLabel),
            ] {
                for can_navigate in [false, true] {
                    div { key: "{variant_name}-{can_navigate}", style: "width:300px",
                        Stepper { label: format!("Closure {variant_name} {can_navigate}"), active_step: 1_usize,
                            horizontal_options: StepperHorizontalOptions {
                                minimum_step_width: 100.0, collapsed_variant: variant,
                            },
                            on_step_click: can_navigate.then(|| EventHandler::new(move |next| requested.set(next))),
                            Step { step: 0_usize, label: "Account" }
                            Step { step: 1_usize, label: "Profile", description: "Your details" }
                            Step { step: 2_usize, label: "Review" }
                        }
                    }
                }
            }
            for (name, density) in [
                ("compact", StepperDensity::Compact),
                ("balanced", StepperDensity::Balanced),
                ("spacious", StepperDensity::Spacious),
            ] {
                for orientation in [StepperOrientation::Horizontal, StepperOrientation::Vertical] {
                    div { key: "{name}-{orientation:?}", style: "width:400px",
                        Stepper { label: format!("Closure {name} {orientation:?}"), active_step: 1_usize,
                            orientation, density, indicator_position: StepperIndicatorPosition::OnTrack,
                            Step { step: 0_usize, label: "Account" }
                            Step { step: 1_usize, label: "Profile" }
                            Step { step: 2_usize, label: "Review" }
                        }
                    }
                }
            }
        }
    }
}
