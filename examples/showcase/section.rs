use dioxus::prelude::*;

use astryx_dioxus::{
    Button, ButtonVariant, HStack, Heading, HeadingLevel, Icon, IconSize, LayoutHeader, Section,
    SectionDivider, SectionVariant, SizeValue, SpacingStep, StackCrossAlignment, Text, TextColor,
    TextType, TextWeight, VStack,
};

#[component]
fn VariantContent(title: &'static str, description: &'static str) -> Element {
    rsx! {
        VStack { gap: SpacingStep::One,
            Text { weight: TextWeight::Bold, "{title}" }
            Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{description}" }
        }
    }
}

#[component]
fn SectionNativeContent() -> Element {
    let mut mounted = use_signal(|| None);
    let mut mounted_height = use_signal(|| None);
    let mut clicks = use_signal(|| 0);
    rsx! {
        button { id: "section-before-region", "Before region" }
        Section { id: "section-native-region", role: "region", aria_label: "Section verification controls",
            min_height: SizeValue::from(120),
            "data-mounted-height": mounted_height(), "data-clicks": clicks(),
            attributes: vec![
                onmounted(move |event: MountedEvent| mounted.set(Some(event.data()))),
                onclick(move |_| clicks += 1),
            ],
            button { id: "section-measure-wrapper", onclick: move |_| {
                if let Some(element) = mounted() {
                    spawn(async move {
                        if let Ok(rect) = element.get_client_rect().await {
                            mounted_height.set(Some(rect.size.height));
                        }
                    });
                }
            }, "Measure wrapper" }
            a { id: "section-native-link", href: "#section-after-region", "Go to next control" }
        }
        button { id: "section-after-region", "After region" }
    }
}

#[component]
pub(super) fn SectionExamples() -> Element {
    rsx! {
        section { id: "section-examples", "data-astryx-theme": "neutral",
            h2 { "Section — original patterns" }
            h3 { "Center a Section with a maximum width" }
            div { id: "section-centered",
                Section {
                    max_width: SizeValue::from(1280),
                    style: "margin-inline-start:auto; margin-inline-end:auto;",
                    VStack { gap: SpacingStep::One,
                        Heading { level: HeadingLevel::Four, "Profile settings" }
                        Text { color: TextColor::SECONDARY, "Manage the information on your profile." }
                    }
                }
            }
            h3 { "Section — Settings form and sidebar" }
            div { id: "section-settings-regions",
                style: "display:grid;gap:var(--spacing-4);grid-template-columns:repeat(auto-fit,minmax(min(100%, 16rem),1fr));",
                form { aria_labelledby: "section-settings-form-title", onsubmit: move |event| event.prevent_default(),
                    Section { id: "section-settings-form",
                        VStack { gap: SpacingStep::Three,
                            Heading { id: "section-settings-form-title", level: HeadingLevel::Four, "Email preferences" }
                            label { r#for: "section-settings-summary",
                                input { id: "section-settings-summary", r#type: "checkbox", name: "email-summary",
                                    style: "margin-inline-end:var(--spacing-2);",
                                }
                                "Send a weekly email summary"
                            }
                        }
                    }
                }
                aside { aria_labelledby: "section-settings-sidebar-title",
                    Section { id: "section-settings-sidebar", variant: SectionVariant::MUTED,
                        width: SizeValue::from("100%"), max_width: SizeValue::from(320),
                        VStack { gap: SpacingStep::One,
                            Heading { id: "section-settings-sidebar-title", level: HeadingLevel::Four, "About summaries" }
                            Text { "Weekly summaries group updates into one email." }
                        }
                    }
                }
            }
            h3 { "Section — Sizing regression cases" }
            div { style: "box-sizing:border-box;width:240px;max-width:260px;height:96px;min-height:80px;padding-inline:10px;",
                Section { id: "section-inherited-size",
                    width: SizeValue::from("inherit"), height: SizeValue::from("inherit"),
                    max_width: SizeValue::from("inherit"), min_height: SizeValue::from("inherit"),
                    padding: SpacingStep::Zero,
                    "Inherited dimensions"
                }
            }
            Section { id: "section-min-height-only", min_height: SizeValue::from(120),
                variant: SectionVariant::MUTED, padding: SpacingStep::Zero,
                dividers: vec![SectionDivider::Bottom],
                div { style: "height:24px;", "Content-height surface" }
            }
            div { id: "section-fluid-size-host", style: "width:480px;height:256px;",
                Section { id: "section-fluid-size",
                    width: SizeValue::from("calc(100% - 32px)"),
                    height: SizeValue::from("calc(50% - 16px)"),
                    max_width: SizeValue::from("min(90%, 320px)"),
                    min_height: SizeValue::from(80),
                    output { "Section dimensions are set by the caller." }
                }
            }
            h3 { "Section — Variants" }
            VStack { id: "section-variants", gap: SpacingStep::Six,
                Section { padding: SpacingStep::Five, VariantContent { title: "Section", description: "White background." } }
                Section { variant: SectionVariant::MUTED, padding: SpacingStep::Five, VariantContent { title: "Wash", description: "Gray background." } }
                VStack {
                    Section { variant: SectionVariant::TRANSPARENT, padding: SpacingStep::Five,
                        VariantContent { title: "Transparent", description: "No background, shows the color behind it." }
                    }
                }
            }
            h3 { "Section — With Dividers" }
            VStack { id: "section-with-dividers", gap: SpacingStep::Zero,
                for (title, description, has_divider) in [("Account", "Manage your profile, email, and password.", true), ("Notifications", "Choose what updates you receive and how.", true), ("Privacy", "Control who can see your activity and data.", false)] {
                    Section { key: "{title}", padding: SpacingStep::Five, dividers: if has_divider { vec![SectionDivider::Bottom] } else { vec![] },
                        VStack { gap: SpacingStep::One,
                            Heading { level: HeadingLevel::Four, "{title}" }
                            Text { color: TextColor::SECONDARY, "{description}" }
                        }
                    }
                }
            }
            h3 { "Section — Default with Wash" }
            VStack { id: "section-wash-highlight", gap: SpacingStep::Two,
                Section { padding: SpacingStep::Four,
                    VStack { gap: SpacingStep::Three, h_align: StackCrossAlignment::Center,
                        VStack { gap: SpacingStep::One, h_align: StackCrossAlignment::Center,
                            Text { text_type: TextType::DISPLAY_3, "Pro Plan" }
                            Text { color: TextColor::SECONDARY, "Everything you need to scale your team." }
                        }
                        VStack { gap: SpacingStep::Two,
                            for feature in ["10 team members", "Unlimited projects", "Priority support", "Advanced analytics"] {
                                HStack { key: "{feature}", gap: SpacingStep::Two, v_align: StackCrossAlignment::Center,
                                    Icon { size: IconSize::Small, icon: rsx! {
                                        svg { view_box: "0 0 24 24", width: "1em", height: "1em", fill: "currentColor",
                                            path { fill_rule: "evenodd", clip_rule: "evenodd", d: "M19.916 4.626a.75.75 0 0 1 .208 1.04l-9 13.5a.75.75 0 0 1-1.154.114l-6-6a.75.75 0 0 1 1.06-1.06l5.353 5.353 8.493-12.74a.75.75 0 0 1 1.04-.207Z" }
                                        }
                                    } }
                                    Text { "{feature}" }
                                }
                            }
                        }
                    }
                }
                Section { variant: SectionVariant::MUTED, padding: SpacingStep::Six,
                    VStack { gap: SpacingStep::Two, h_align: StackCrossAlignment::Center,
                        HStack { gap: SpacingStep::Two, v_align: StackCrossAlignment::Center,
                            Text { text_type: TextType::DISPLAY_3, "$49" }
                            Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "/ month" }
                        }
                        Button { label: "Upgrade", variant: ButtonVariant::Primary }
                    }
                }
            }
            h3 { "Section — Default story comparison" }
            div { id: "section-reference-default",
                style: "background:var(--color-background-surface);padding:var(--spacing-6);",
                Section { width: SizeValue::from(300),
                    p { style: "margin:0;font-family:var(--font-family-body);color:var(--color-text-primary);",
                        "A section with default padding. Sections are used to define distinct areas within a page."
                    }
                }
            }
            h3 { "Section — Nested padding and layout defaults" }
            Section { id: "section-edge-insets", dir: "rtl", padding: SpacingStep::Six,
                padding_inline: SpacingStep::Two, padding_inline_start: SpacingStep::Five,
                padding_block_start: SpacingStep::Three, padding_block_end: SpacingStep::One,
                Section { id: "section-first-child", "data-container-corner": "true",
                    dividers: vec![SectionDivider::Start], "First child"
                }
                div { span { id: "section-deep-bleed-reader", "data-container-corner": "true", "Reader" } }
                div { id: "section-overlay-probe", "data-astryx-layer-root": "",
                    Section { "Overlay inset" }
                }
                LayoutHeader { id: "section-layout-default", "Layout header" }
                Section { id: "section-last-child", "data-container-corner": "true", "Last child" }
            }
            h3 { "Section — Native content" }
            SectionNativeContent {}
        }
    }
}
