use dioxus::prelude::*;

use astryx_dioxus::{
    Card, CardVariant, Grid, GridColumns, HStack, Heading, HeadingLevel, Link, ScrollAxis,
    ScrollOverscroll, ScrollableArea, ScrollableAreaRole, ScrollableAreaStickyContainment,
    SizeValue, SpacingStep, StackCrossAlignment, StackMainAlignment, Text, TextColor, TextType,
    TextWeight, VStack,
};

const GROUPS: [(&str, [&str; 4]); 4] = [
    (
        "Recently opened",
        [
            "Q3 launch brief",
            "Pricing rework",
            "Onboarding flow v4",
            "Support macros",
        ],
    ),
    (
        "Shared with you",
        [
            "Brand refresh",
            "Checkout audit",
            "Partner deck",
            "Research synthesis",
        ],
    ),
    (
        "Templates",
        [
            "Weekly report",
            "Launch checklist",
            "Design review",
            "Retro board",
        ],
    ),
    (
        "Archived",
        [
            "2025 roadmap",
            "Legacy pricing",
            "Old brand kit",
            "Beta feedback",
        ],
    ),
];

#[component]
fn FileGroup(index: usize, #[props(default)] is_sticky: bool) -> Element {
    let (title, files) = GROUPS[index];
    rsx! {
        div {
            h4 { style: if is_sticky { "position:sticky;inset-block-start:0;background:var(--color-background-surface);margin:0;padding:8px" } else { "margin:0;padding:8px" }, "{title}" }
            for file in files {
                div { key: "{file}", style: "padding:12px;border-block-end:1px solid var(--color-border)", "{file}" }
            }
        }
    }
}

#[component]
fn ScrollableAreaInlineRail() -> Element {
    const FILES: [(&str, &str); 7] = [
        ("Q3 launch brief", "Edited 2 days ago"),
        ("Pricing rework", "Edited 3 days ago"),
        ("Onboarding flow v4", "Edited 4 days ago"),
        ("Support macros", "Edited last week"),
        ("Brand refresh", "Priya Raman"),
        ("Checkout audit", "Tomas Lindqvist"),
        ("Partner deck", "Ines Okafor"),
    ];
    rsx! {
        Card { id: "scroll-area-rail-card", width: SizeValue::from(460), padding: SpacingStep::Four,
            VStack { gap: SpacingStep::Three,
                HStack { h_align: StackMainAlignment::Between, v_align: StackCrossAlignment::Center,
                    VStack { gap: SpacingStep::Half,
                        Heading { id: "scroll-area-rail-heading", level: HeadingLevel::Three, "Workspace files" }
                        Text { text_type: TextType::SUPPORTING, "Recently opened" }
                    }
                    Link { href: "#scroll-area-block", "View all" }
                }
                ScrollableArea {
                    id: "scroll-area-inline", axis: ScrollAxis::Inline, role: ScrollableAreaRole::Region,
                    label: "Recently opened files", is_full_bleed: true, padding_inline: SpacingStep::Four,
                    padding_block_start: SpacingStep::Half, padding_block_end: SpacingStep::Four,
                    HStack { gap: SpacingStep::Two,
                        for (title, details) in FILES {
                            Card { key: "{title}", variant: CardVariant::MUTED, padding: SpacingStep::Three, width: SizeValue::from(170),
                                VStack { gap: SpacingStep::One,
                                    Text { weight: TextWeight::Medium, max_lines: 1, "{title}" }
                                    Text { text_type: TextType::SUPPORTING, max_lines: 1, "{details}" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

type File = (&'static str, &'static str);

const RECENT: [File; 4] = [
    ("Q3 launch brief", "Edited 2 days ago"),
    ("Pricing rework", "Edited 3 days ago"),
    ("Onboarding flow v4", "Edited 4 days ago"),
    ("Support macros", "Edited last week"),
];
static SHARED: [File; 6] = [
    ("Brand refresh", "Priya Raman"),
    ("Checkout audit", "Tomas Lindqvist"),
    ("Partner deck", "Ines Okafor"),
    ("Research synthesis", "Mei Watanabe"),
    ("Tax region notes", "Hugo Bernard"),
    ("SSO rollout plan", "Sofia Marchetti"),
];
static TEMPLATES: [File; 6] = [
    ("Weekly report", "Used 24 times"),
    ("Launch checklist", "Used 18 times"),
    ("Design review", "Used 11 times"),
    ("Retro board", "Used 9 times"),
    ("Project brief", "Used 7 times"),
    ("Postmortem", "Used 4 times"),
];
static ARCHIVED: [File; 6] = [
    ("2025 roadmap", "Archived in March"),
    ("Legacy pricing", "Archived in March"),
    ("Old brand kit", "Archived in January"),
    ("Beta feedback", "Archived in January"),
    ("Q4 survey results", "Archived in January"),
    ("Offsite agenda", "Archived last year"),
];

#[component]
fn FileCard(file: File) -> Element {
    let (title, meta) = file;
    rsx! {
        Card { variant: CardVariant::MUTED, padding: SpacingStep::Three,
            VStack { gap: SpacingStep::One,
                Text { weight: TextWeight::Medium, max_lines: 1, "{title}" }
                Text { text_type: TextType::SUPPORTING, max_lines: 1, "{meta}" }
            }
        }
    }
}

#[component]
fn FileGrid(files: &'static [File]) -> Element {
    rsx! {
        Grid { columns: GridColumns::Fixed(2), gap: SpacingStep::Two,
            for file in files.iter().copied() { FileCard { key: "{file.0}", file } }
        }
    }
}

#[component]
fn PanelTitle(
    title: &'static str,
    detail: &'static str,
    padding_block_end: Option<SpacingStep>,
) -> Element {
    rsx! {
        VStack { gap: SpacingStep::Half, padding_block_end,
            Heading { level: HeadingLevel::Three, "{title}" }
            Text { text_type: TextType::SUPPORTING, "{detail}" }
        }
    }
}

#[component]
fn ScrollableAreaShowcase() -> Element {
    let sections: [(&str, &[File]); 3] = [
        ("Recently opened", &RECENT),
        ("Shared with you", &SHARED[..4]),
        ("Archived", &ARCHIVED[..4]),
    ];
    rsx! {
        Card { width: SizeValue::from(380), padding: SpacingStep::Zero,
            ScrollableArea { id: "scroll-area-block", role: ScrollableAreaRole::Region,
                label: "Workspace files", height: SizeValue::from(300), padding: SpacingStep::Four,
                VStack { gap: SpacingStep::Four,
                    PanelTitle { title: "Workspace files", detail: "12 files across 3 sections" }
                    for (label, files) in sections {
                        VStack { key: "{label}", gap: SpacingStep::Two,
                            Text { text_type: TextType::LABEL, color: TextColor::SECONDARY, "{label}" }
                            FileGrid { files }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn StickySectionLabel(label: &'static str) -> Element {
    rsx! {
        div { style: "position:sticky;inset-block-start:0;z-index:1;background-color:var(--color-background-card);padding-block:var(--spacing-2)",
            Text { text_type: TextType::LABEL, color: TextColor::SECONDARY, "{label}" }
        }
    }
}

#[component]
fn ScrollableAreaStickyGroupHeaders() -> Element {
    let sections: [(&str, &[File]); 3] = [
        ("Recently opened", &RECENT),
        ("Shared with you", &SHARED[..4]),
        ("Archived", &ARCHIVED[..4]),
    ];
    rsx! {
        Card { width: SizeValue::from(380), padding: SpacingStep::Zero,
            ScrollableArea { id: "scroll-area-catalog-sticky", role: ScrollableAreaRole::Region,
                label: "Workspace files", height: SizeValue::from(300), padding: SpacingStep::Four,
                PanelTitle { title: "Workspace files", detail: "12 files across 3 sections", padding_block_end: SpacingStep::Two }
                for (label, files) in sections {
                    section { key: "{label}", StickySectionLabel { label } FileGrid { files } }
                }
            }
        }
    }
}

#[component]
fn ScrollableAreaStickyPassthrough() -> Element {
    rsx! {
        Card { width: SizeValue::from(400), padding: SpacingStep::Zero,
            ScrollableArea { id: "scroll-area-catalog-passthrough", role: ScrollableAreaRole::Region,
                label: "Workspace files", height: SizeValue::from(300), padding: SpacingStep::Four,
                PanelTitle { title: "Workspace files", detail: "18 files across 3 sections", padding_block_end: SpacingStep::Two }
                // Neither inner area is height-constrained; only Templates keeps a sticky boundary.
                ScrollableArea { id: "scroll-area-catalog-pass", label: "Shared with you",
                    StickySectionLabel { label: "Shared with you" }
                    FileGrid { files: &SHARED }
                }
                ScrollableArea { id: "scroll-area-catalog-hold", label: "Templates",
                    sticky_containment: ScrollableAreaStickyContainment::Always,
                    StickySectionLabel { label: "Templates" }
                    FileGrid { files: &TEMPLATES }
                }
                StickySectionLabel { label: "Archived" }
                FileGrid { files: &ARCHIVED }
            }
        }
    }
}

#[component]
fn OverscrollSection(
    id: &'static str,
    label: &'static str,
    files: &'static [File],
    overscroll: ScrollOverscroll,
    instruction: &'static str,
) -> Element {
    rsx! {
        VStack { gap: SpacingStep::Two,
            Text { text_type: TextType::LABEL, color: TextColor::SECONDARY, "{label}" }
            ScrollableArea { id, label, overscroll, height: SizeValue::from(150), padding: SpacingStep::Two,
                style: "border:var(--border-width) solid var(--color-border);border-radius:var(--radius-element)",
                FileGrid { files }
            }
            Text { text_type: TextType::SUPPORTING, "{instruction}" }
        }
    }
}

#[component]
fn ScrollableAreaOverscrollChaining() -> Element {
    rsx! {
        Card { width: SizeValue::from(400), padding: SpacingStep::Zero,
            ScrollableArea { id: "scroll-area-catalog-overscroll", role: ScrollableAreaRole::Region,
                label: "Workspace files", height: SizeValue::from(300), padding: SpacingStep::Four,
                VStack { gap: SpacingStep::Four,
                    PanelTitle { title: "Workspace files", detail: "Two sections, two edge policies" }
                    OverscrollSection { id: "scroll-area-catalog-allow", label: "Shared with you", files: &SHARED,
                        overscroll: ScrollOverscroll::Allow, instruction: "Scroll past the end and the panel keeps going."
                    }
                    OverscrollSection { id: "scroll-area-catalog-contain", label: "Archived", files: &ARCHIVED,
                        overscroll: ScrollOverscroll::Contain, instruction: "Scroll past the end and the panel stays where it is."
                    }
                }
            }
        }
    }
}

#[component]
fn ScrollableAreaTwoAxisBoard() -> Element {
    let columns: [(&str, &[File]); 4] = [
        ("Recently opened", &RECENT),
        ("Shared with you", &SHARED[..4]),
        ("Templates", &TEMPLATES[..4]),
        ("Archived", &ARCHIVED[..4]),
    ];
    rsx! {
        Card { width: SizeValue::from(420), padding: SpacingStep::Zero,
            ScrollableArea { id: "scroll-area-catalog-board", axis: ScrollAxis::Both, role: ScrollableAreaRole::Region,
                label: "Workspace board", height: SizeValue::from(300), padding: SpacingStep::Four,
                VStack { gap: SpacingStep::Four,
                    PanelTitle { title: "Workspace board", detail: "16 files across 4 sections" }
                    HStack { gap: SpacingStep::Three, v_align: StackCrossAlignment::Start,
                        for (label, files) in columns {
                            VStack { key: "{label}", gap: SpacingStep::Two, width: SizeValue::from(180),
                                Text { text_type: TextType::LABEL, color: TextColor::SECONDARY, "{label}" }
                                for file in files.iter().copied() { FileCard { key: "{file.0}", file } }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub(super) fn ScrollableAreaExamples() -> Element {
    let mut is_tall = use_signal(|| true);
    rsx! {
        section { id: "scrollable-area-examples", "data-astryx-theme": "neutral",
            h2 { "ScrollableArea" }
            ScrollableAreaShowcase {}
            h3 { "ScrollableArea — Inline Rail" }
            ScrollableAreaInlineRail {}
            h3 { "Sticky group headers" }
            ScrollableArea { id: "scroll-area-sticky", label: "Workspace files with sticky groups", width: SizeValue::from(460), height: SizeValue::from(300),
                for index in [0, 1, 3] { FileGroup { key: "{index}", index, is_sticky: true } }
            }
            h3 { "Sticky passthrough" }
            ScrollableArea { label: "Workspace files with nested sticky headers", width: SizeValue::from(460), height: SizeValue::from(300),
                ScrollableArea { id: "scroll-area-pass", label: "Shared with you", FileGroup { index: 1, is_sticky: true } }
                ScrollableArea { id: "scroll-area-hold", label: "Templates", sticky_containment: ScrollableAreaStickyContainment::Always, FileGroup { index: 2, is_sticky: true } }
                FileGroup { index: 3, is_sticky: true }
            }
            h3 { "Two-axis board" }
            ScrollableArea { id: "scroll-area-both", label: "Workspace board", axis: ScrollAxis::Both, width: SizeValue::from(460), height: SizeValue::from(150),
                div { style: "display:flex;gap:12px",
                    for index in 0..4 { div { key: "{index}", style: "width:200px", FileGroup { index } } }
                }
            }
            h3 { "Overscroll chaining" }
            ScrollableArea { label: "Workspace files with nested scrollers", width: SizeValue::from(460), height: SizeValue::from(300),
                h4 { "Shared with you" }
                ScrollableArea { id: "scroll-area-allow", label: "Shared with you", height: SizeValue::from(120), FileGroup { index: 1 } }
                h4 { "Archived" }
                ScrollableArea { id: "scroll-area-contain", label: "Archived", height: SizeValue::from(120), overscroll: ScrollOverscroll::Contain, FileGroup { index: 3 } }
                FileGroup { index: 2 }
            }
            h3 { "Changing content" }
            button { id: "scroll-area-toggle", onclick: move |_| is_tall.toggle(), "Toggle overflow" }
            ScrollableArea { id: "scroll-area-change", label: "Changing files", width: SizeValue::from(240), height: SizeValue::from(120),
                overscroll: ScrollOverscroll::Contain,
                div { style: if is_tall() { "height:240px" } else { "height:24px" }, "Files" }
            }
            h3 { "ScrollableArea — Sticky Section Labels" }
            ScrollableAreaStickyGroupHeaders {}
            h3 { "ScrollableArea — Sticky Passthrough" }
            ScrollableAreaStickyPassthrough {}
            h3 { "ScrollableArea — Overscroll" }
            ScrollableAreaOverscrollChaining {}
            h3 { "ScrollableArea — Two-Axis Board" }
            ScrollableAreaTwoAxisBoard {}
        }
    }
}
