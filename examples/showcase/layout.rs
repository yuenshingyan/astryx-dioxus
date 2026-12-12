use dioxus::prelude::*;

use astryx_dioxus::{
    AppShell, Badge, BadgeVariant, Button, ButtonVariant, Card, CardVariant, HStack, Heading,
    HeadingLevel, Layout, LayoutContent, LayoutFooter, LayoutHeader, LayoutHeight, LayoutPanel,
    List, ListItem, Section, SectionVariant, SideNav, SideNavItem, SizeValue, SpacingStep,
    StackCrossAlignment, StackMainAlignment, Table, TableBody, TableCell, TableHeader,
    TableHeaderCell, TableRow, Text, TextColor, TextType, VStack,
};

#[component]
fn Band(title: &'static str) -> Element {
    rsx! { LayoutHeader { has_divider: true, Heading { level: HeadingLevel::Four, "{title}" } } }
}

#[component]
fn Actions(primary: Option<&'static str>, secondary: Option<&'static str>) -> Element {
    rsx! { LayoutFooter { has_divider: true,
        HStack { gap: SpacingStep::Two, h_align: StackMainAlignment::End,
            if let Some(label) = secondary { Button { label, variant: ButtonVariant::Secondary } }
            if let Some(label) = primary { Button { label, variant: ButtonVariant::Primary } }
        }
    } }
}

#[component]
fn DemoList(items: &'static [&'static str], selected: &'static str) -> Element {
    rsx! {
        List {
            for &item in items {
                ListItem { key: "{item}", label: item, aria_current: (item == selected).then_some("true"),
                    style: if item == selected { "background-color:var(--color-accent-muted)".to_owned() } else { String::new() },
                }
            }
        }
    }
}

#[component]
fn OrdersPage() -> Element {
    rsx! {
        AppShell { style: "block-size:320px",
            side_nav: rsx! {
                SideNav {
                    SideNavItem { label: "Orders", is_selected: true }
                    SideNavItem { label: "Customers" }
                    SideNavItem { label: "Settings" }
                }
            },
            Layout { id: "layout-orders",
                header: rsx! {
                    LayoutHeader { has_divider: true, Heading { level: HeadingLevel::One, "Orders" } }
                },
                end: rsx! {
                    LayoutPanel { width: SizeValue::from(320), has_divider: true, role: "complementary", label: "Order details",
                        VStack { gap: SpacingStep::Two,
                            Heading { level: HeadingLevel::Two, "Order #1042" }
                            Text { color: TextColor::SECONDARY, "Shipped · 3 items · $184.00" }
                        }
                    }
                },
                content: rsx! {
                    LayoutContent { Text { "Select an order to see its shipping and payment details." } }
                },
            }
        }
    }
}

#[component]
fn WidthProbes() -> Element {
    rsx! {
        details { id: "layout-width-probes",
            summary { "Content-width geometry" }
            for (id, width, has_start, has_end) in [
                ("layout-no-panels-width", SizeValue::from(360), false, false),
                ("layout-start-width", SizeValue::from(360), true, false),
                ("layout-length-var", SizeValue::from("calc(var(--demo-frame))"), false, true),
                ("layout-both-width", SizeValue::from(360), true, true),
                ("layout-percent-width", SizeValue::from("60%"), false, false),
                ("layout-percent-math", SizeValue::from("min(400px, 60%)"), false, true),
                ("layout-percent-calc", SizeValue::from("calc(100% - 240px)"), true, false),
                ("layout-percent-max", SizeValue::from("max(240px, 60%)"), false, true),
                ("layout-percent-clamp", SizeValue::from("clamp(240px, 60%, 400px)"), true, true),
                ("layout-bare-var", SizeValue::from("var(--demo-frame)"), false, false),
                ("layout-intrinsic-width", SizeValue::from("fit-content"), false, false),
            ] {
                Layout { key: "{id}", id, style: "width:600px;height:180px;--demo-frame:360px",
                    content_width: width, padding: SpacingStep::Two,
                    header: rsx! { Band { title: "Title" } },
                    footer: rsx! { LayoutFooter { has_divider: true, "Footer" } },
                    // Keep panel gap collapse out of the header/footer width-cap measurements.
                    start: rsx! { if has_start { LayoutPanel { width: SizeValue::from(120), has_divider: true, "Start" } } },
                    end: rsx! { if has_end { LayoutPanel { width: SizeValue::from(120), has_divider: true, "End" } } },
                    LayoutContent { div { style: "min-width:80px;height:340px", "Content" } }
                }
            }
        }
    }
}

#[component]
fn GeometryProbes() -> Element {
    rsx! {
        h3 { "Geometry and inset boundaries" }
        Layout { id: "layout-arbitrary-content", style: "width:600px;height:180px", content_width: SizeValue::from(360),
            start: rsx! { LayoutPanel { width: SizeValue::from(120), padding: SpacingStep::Zero,
                LayoutContent { padding: SpacingStep::Zero, "Panel content" }
            } },
            section { id: "layout-arbitrary-lane", "Arbitrary main content" }
        }
        for (id, width) in [("layout-string-zero", SizeValue::from("0")), ("layout-numeric-zero", SizeValue::from(0))] {
            Layout { key: "{id}", id, style: "width:600px;height:100px", padding: SpacingStep::Zero, content_width: width,
                LayoutContent { "Zero alignment width" }
            }
        }
        for (id, height) in [("layout-fill-probe", LayoutHeight::Fill), ("layout-auto-probe", LayoutHeight::Auto)] {
            Section { key: "{id}", width: SizeValue::from(600), height: SizeValue::from(180),
                padding_inline_start: SpacingStep::Two, padding_inline_end: SpacingStep::Three,
                padding_block_start: SpacingStep::Four, padding_block_end: SpacingStep::Six,
                Layout { id, height,
                    header: rsx! { LayoutHeader { "Title" } },
                    LayoutContent { div { style: "height:300px", "Tall content" } }
                }
            }
        }
        div { style: "width:600px;height:180px;--layout-padding-outer-x:initial;--layout-padding-outer-y:initial;--layout-padding-inner-x:initial;--layout-padding-inner-y:initial",
            Layout { padding: SpacingStep::Zero,
                Layout { id: "layout-nested-default-inset",
                    LayoutContent { "Nested default inset" }
                }
            }
        }
        Section { width: SizeValue::from(600), padding: SpacingStep::Six,
            Layout { padding: SpacingStep::Zero, content_width: SizeValue::from(360),
                header: rsx! { LayoutHeader { id: "layout-outer-inset", "Outer title" } },
                Layout { id: "layout-nested-inset", role: "region", aria_label: "Nested workspace",
                    header: rsx! { LayoutHeader { "Nested title" } },
                    LayoutContent { "Nested content" }
                }
            }
        }
    }
}

#[component]
pub(super) fn LayoutExamples() -> Element {
    let mut has_panel = use_signal(|| true);
    rsx! {
        section { id: "layout-examples", "data-astryx-theme": "neutral",
            h2 { "Layout — original arrangements" }
            h3 { "Page with a details panel inside AppShell" }
            OrdersPage {}
            h3 { "Layout — Basic Card" }
            Card { height: SizeValue::from(300), width: SizeValue::from("100%"), style: "max-width:400px",
                Layout { id: "layout-basic", header: rsx! { Band { title: "Card Title" } },
                    footer: rsx! { Actions { secondary: "Cancel", primary: "Save" } },
                    LayoutContent { VStack { gap: SpacingStep::Three,
                        Text { "This is a basic card layout with a header, scrollable content area, and footer. The layout automatically handles padding and spacing between sections." }
                        Text { "When content exceeds the available height, the content area scrolls independently while the header and footer stay fixed in place." }
                        Text { "This pattern works well for modal dialogs, detail panels, and any card where the amount of content is unpredictable." }
                        Text { "The dividers between header, content, and footer provide clear visual boundaries between the fixed and scrollable regions." }
                    } }
                }
            }
            h3 { "Layout — Content Only" }
            Card { width: SizeValue::from("100%"), style: "max-width:400px",
                Layout { id: "layout-content-only", LayoutContent { VStack { gap: SpacingStep::Three,
                    Heading { level: HeadingLevel::Four, "Simple Content" }
                    Text { "A layout can have just content without header or footer. This is useful for simple cards or content blocks that don't need structured sections." }
                } } }
            }
            h3 { "Layout — Content Width" }
            Layout { id: "layout-width", content_width: SizeValue::from(360),
                header: rsx! { Band { title: "Centered Form" } }, footer: rsx! { Actions { secondary: "Cancel", primary: "Submit" } },
                LayoutContent { VStack { gap: SpacingStep::Three,
                    Text { "The contentWidth prop constrains content to a maximum width and centers it within the layout. Dividers remain full-bleed while content stays narrow and readable." }
                    Text { color: TextColor::SECONDARY, "Common widths: 640 for forms, 960 for content pages." }
                } }
            }
            h3 { "Layout — Dual Panel" }
            Card { width: SizeValue::from("100%"), style: "max-width:500px",
                Layout { id: "layout-dual", header: rsx! { Band { title: "File Browser" } },
                    start: rsx! { LayoutPanel { width: SizeValue::from(120), has_divider: true,
                        VStack { gap: SpacingStep::One,
                            Text { text_type: TextType::LABEL, color: TextColor::SECONDARY, "Folders" }
                            DemoList { items: &["Documents", "Projects", "Downloads"], selected: "Projects" }
                        }
                    } },
                    end: rsx! { LayoutPanel { width: SizeValue::from(120), has_divider: true,
                        VStack { gap: SpacingStep::Two,
                            Text { text_type: TextType::LABEL, color: TextColor::SECONDARY, "Details" }
                            Text { "Select a file to view details" }
                        }
                    } },
                    LayoutContent {
                        VStack { gap: SpacingStep::Two,
                            Text { text_type: TextType::LABEL, color: TextColor::SECONDARY, "Files" }
                            Card { variant: CardVariant::MUTED, Text { "Select a folder to view its contents" } }
                        }
                    }
                }
            }
            h3 { "Layout — Full Bleed Content" }
            Card { width: SizeValue::from("100%"), style: "max-width:400px",
                Layout { id: "layout-bleed", header: rsx! { Band { title: "Full Bleed Example" } },
                    footer: rsx! { Actions { secondary: "Close" } },
                    LayoutContent { padding: SpacingStep::Zero,
                        Section { variant: SectionVariant::MUTED,
                            Text { "Section automatically escapes the parent container padding to fill edge-to-edge. Useful for wash backgrounds, tables, or images that need to span the full width." }
                        }
                        Table { label: "Files",
                            TableHeader { TableRow { TableHeaderCell { "Name" } TableHeaderCell { "Size" } } }
                            TableBody { TableRow { TableCell { "report.pdf" } TableCell { "184 KB" } } }
                        }
                    }
                }
            }
            h3 { "Layout" }
            Section { padding: SpacingStep::Four,
                Layout { id: "layout-showcase",
                    header: rsx! { LayoutHeader { has_divider: true,
                        HStack { gap: SpacingStep::Two, v_align: StackCrossAlignment::Center,
                            Heading { level: HeadingLevel::Four, "Projects" }
                            Badge { variant: BadgeVariant::INFO, label: "3 active" }
                        }
                    } },
                    start: rsx! { LayoutPanel { width: SizeValue::from(140), has_divider: true,
                        DemoList { items: &["Dashboard", "Analytics", "Settings"], selected: "Dashboard" }
                    } },
                    footer: rsx! { Actions { primary: "New Project" } },
                    LayoutContent { VStack { gap: SpacingStep::Two,
                        Heading { level: HeadingLevel::Five, "Welcome back" }
                        Text { color: TextColor::SECONDARY, "You have 3 active projects and 2 pending reviews." }
                    } }
                }
            }
            h3 { "Layout — Sidebar Navigation" }
            Card { width: SizeValue::from("100%"), style: "max-width:500px",
                Layout { id: "layout-sidebar", header: rsx! { Band { title: "Settings" } },
                    start: rsx! { LayoutPanel { width: SizeValue::from(150), has_divider: true, role: "navigation",
                        DemoList { items: &["General", "Account", "Privacy", "Notifications", "Security"], selected: "General" }
                    } },
                    footer: rsx! { Actions { secondary: "Reset", primary: "Save Changes" } },
                    LayoutContent { VStack { gap: SpacingStep::Three,
                        Heading { level: HeadingLevel::Five, "General Settings" }
                        Text { "Configure your general preferences here. The sidebar navigation allows you to switch between different settings sections." }
                    } }
                }
            }
            h3 { "Slot changes" }
            button { id: "layout-toggle-panel", onclick: move |_| has_panel.toggle(), "Toggle header, start and footer" }
            Layout { id: "layout-slot-changes", style: "width:600px;height:180px", content_width: SizeValue::from(360),
                padding: SpacingStep::Two,
                header: rsx! { if has_panel() { LayoutHeader { has_divider: true, "Header" } } },
                start: rsx! { if has_panel() { LayoutPanel { id: "layout-test-panel", width: SizeValue::from(120), has_divider: true, "Start" } } },
                footer: rsx! { if has_panel() { LayoutFooter { has_divider: true, "Footer" } } },
                LayoutContent { id: "layout-test-content", div { style: "height:340px", "Content" } }
            }
            GeometryProbes {}
            WidthProbes {}
        }
    }
}
