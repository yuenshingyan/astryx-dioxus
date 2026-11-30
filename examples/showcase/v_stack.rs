use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, Card, HStack, Heading, HeadingLevel, Item, SizeValue, SpacingStep, StackCrossAlignment,
    StackItem, StackItemCrossAlignSelf, StackItemSize, StackMainAlignment, StackRenderProps,
    StackWrap, Text, TextColor, TextTag, TextType, VStack,
};

#[component]
pub(super) fn VStackExamples() -> Element {
    rsx! {
        section { id: "v-stack-examples", "data-astryx-theme": "neutral",
            h2 { "VStack — original patterns" }
            VStackBasic {}
            VStackShowcase {}
            h3 { "Playground" }
            VStack { id: "v-stack-playground", gap: SpacingStep::Two,
                for index in 1..=3 {
                    Card { key: "{index}", padding: SpacingStep::Three, "Item {index}" }
                }
            }
            h3 { "With Items" }
            VStack { id: "v-stack-with-items", gap: SpacingStep::Two,
                Item { label: "Item 1" }
                Item { label: "Item 2" }
            }
            VStackLayoutChecks {}
        }
    }
}

#[component]
fn VStackBasic() -> Element {
    rsx! {
        h3 { "VStack — Basic" }
        VStack { id: "v-stack-basic", gap: SpacingStep::Three,
            Heading { level: HeadingLevel::Five, "Weekly Report" }
            Text { tag: TextTag::P, style: "margin:0", color: TextColor::SECONDARY, "VStack arranges its children in a vertical column." }
            Text { tag: TextTag::P, style: "margin:0", color: TextColor::SECONDARY, "The gap prop controls the spacing between each item." }
        }
    }
}

#[component]
fn VStackShowcase() -> Element {
    rsx! {
        h3 { "V Stack" }
        HStack { id: "v-stack-gap-showcase", gap: SpacingStep::Ten, h_align: StackMainAlignment::Center,
            for (step, gap) in [(2, SpacingStep::Two), (4, SpacingStep::Four), (6, SpacingStep::Six)] {
                VStack { key: "{step}", gap: SpacingStep::Two,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "gap={step}" }
                    VStack { id: "v-stack-gap-{step}", gap,
                        Badge { label: "Step 1" }
                        Badge { label: "Step 2" }
                        Badge { label: "Step 3" }
                    }
                }
            }
        }
    }
}

#[component]
fn VStackLayoutChecks() -> Element {
    let mut clicks = use_signal(|| 0);
    rsx! {
        details { id: "v-stack-layout-checks",
            summary { "VStack layout and native root" }
            VStack {
                id: "v-stack-native-root", "aria-label": "VStack example pages",
                as_element: |props: StackRenderProps| rsx! { nav { ..props.attributes, {props.children} } },
                class: "v-stack-caller", style: "box-sizing:content-box;width:1px;height:2px;max-width:3px;min-height:4px",
                width: SizeValue::from(160), height: SizeValue::from("calc(40px + 40px)"),
                max_width: SizeValue::from("144px"), min_height: SizeValue::from(90),
                padding: SpacingStep::Three, padding_inline: SpacingStep::Two,
                padding_block: SpacingStep::Four, padding_inline_start: SpacingStep::Zero,
                padding_block_end: SpacingStep::Half,
                align: StackCrossAlignment::Start, h_align: StackCrossAlignment::End,
                justify: StackMainAlignment::End, v_align: StackMainAlignment::Between,
                gap: SpacingStep::OneAndHalf, wrap: StackWrap::Nowrap,
                onmounted: mark_mounted_root, onclick: move |_| clicks += 1,
                "data-clicks": "{clicks}",
                a { href: "#v-stack-gap-showcase", "Gap examples" }
                a { href: "#v-stack-playground", "Card examples" }
            }
            for (name, wrap) in [("default", None), ("wrap", Some(StackWrap::Wrap)), ("wrap-reverse", Some(StackWrap::WrapReverse))] {
                VStack { key: "{name}", "data-wrap-case": name, wrap,
                    width: SizeValue::from(120), height: SizeValue::from(60), gap: SpacingStep::One,
                    for label in ["A", "B", "C"] {
                        span { key: "{label}", style: "flex:none;height:32px", "{label}" }
                    }
                }
            }
            VStack { id: "v-stack-scroll-frame", height: SizeValue::from(80), width: SizeValue::from(140),
                StackItem { id: "v-stack-static", size: StackItemSize::Static, cross_align_self: StackItemCrossAlignSelf::End,
                    style: "width:48px;height:24px", "Fixed"
                }
                StackItem { id: "v-stack-fill", size: StackItemSize::Fill, is_scrollable: true,
                    style: "display:flex;flex-direction:column",
                    VStack { id: "v-stack-overflow", is_scrollable: true,
                        div { style: "flex:none;height:180px", "Scrollable content" }
                    }
                }
            }
        }
    }
}

fn mark_mounted_root(event: MountedEvent) {
    #[cfg(target_arch = "wasm32")]
    if let Some(node) = event.data().downcast::<web_sys::Element>() {
        let _ = node.set_attribute("data-root-mounted", "true");
    }
    #[cfg(not(target_arch = "wasm32"))]
    drop(event);
}
