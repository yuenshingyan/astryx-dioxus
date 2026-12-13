use dioxus::prelude::*;

use astryx_dioxus::{
    Badge, HStack, SizeValue, SpacingStep, StackCrossAlignment, StackItem, StackItemSize,
    StackMainAlignment, StackRenderProps, StackWrap, Text, TextColor, TextType, VStack,
};

#[component]
pub(super) fn HStackExamples() -> Element {
    rsx! {
        section { id: "h-stack-examples", "data-astryx-theme": "neutral",
            h2 { "H Stack" }
            h3 { "HStack — Basic" }
            HStackBasic {}
            h3 { "HStack" }
            HStackShowcase {}
            h3 { "Source example" }
            HStack { id: "h-stack-source-example", gap: SpacingStep::Two,
                span { "Item 1" }
                span { "Item 2" }
            }
            HStackNativeRoot {}
            HStackLayoutProbes {}
        }
    }
}

#[component]
fn HStackBasic() -> Element {
    rsx! {
        HStack { id: "h-stack-basic", gap: SpacingStep::Two, v_align: StackCrossAlignment::Center,
            Badge { label: "React" }
            Badge { label: "TypeScript" }
            Badge { label: "Node.js" }
        }
    }
}

#[component]
fn HStackShowcase() -> Element {
    rsx! {
        VStack { id: "h-stack-showcase", width: SizeValue::from("100%"), style: "max-width:400px", gap: SpacingStep::Six,
            for (id, label, alignment, gap, items) in [
                ("h-stack-start", "HAlign: start", None, SpacingStep::Two, ["React", "TypeScript", "Node.js"]),
                ("h-stack-center", "HAlign: center", Some(StackMainAlignment::Center), SpacingStep::Four, ["Design", "Engineering", "Product"]),
                ("h-stack-between", "HAlign: between", Some(StackMainAlignment::Between), SpacingStep::Two, ["Start", "Middle", "End"]),
            ] {
                VStack { key: "{id}", gap: SpacingStep::Two,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{label}" }
                    HStack { id, h_align: alignment, gap,
                        for label in items { Badge { key: "{label}", label } }
                    }
                }
            }
        }
    }
}

#[component]
fn HStackLayoutProbes() -> Element {
    rsx! {
        details { id: "h-stack-layout-probes",
            summary { "Layout verification" }
            for (name, value) in [
                ("start", StackMainAlignment::Start),
                ("center", StackMainAlignment::Center),
                ("end", StackMainAlignment::End),
                ("between", StackMainAlignment::Between),
                ("around", StackMainAlignment::Around),
                ("evenly", StackMainAlignment::Evenly),
            ] {
                for mode in ["explicit", "alias", "conflict"] {
                    HStack { key: "main-{name}-{mode}", id: "h-stack-main-{name}-{mode}",
                        h_align: if mode == "alias" { None } else { Some(value) },
                        justify: if mode == "conflict" { Some(StackMainAlignment::End) } else if mode == "alias" { Some(value) } else { None },
                        width: SizeValue::from(240), height: SizeValue::from(60),
                        for index in 0..3 {
                            span { key: "{index}", style: "flex:0 0 20px;min-height:10px" }
                        }
                    }
                }
            }
            for (name, value) in [
                ("default", None),
                ("start", Some(StackCrossAlignment::Start)),
                ("center", Some(StackCrossAlignment::Center)),
                ("end", Some(StackCrossAlignment::End)),
                ("stretch", Some(StackCrossAlignment::Stretch)),
            ] {
                for mode in ["explicit", "alias", "conflict"] {
                    HStack { key: "cross-{name}-{mode}", id: "h-stack-cross-{name}-{mode}",
                        v_align: if mode == "alias" { None } else { value },
                        align: if mode == "conflict" && value.is_some() { Some(StackCrossAlignment::End) } else if mode == "alias" { value } else { None },
                        width: SizeValue::from(240), height: SizeValue::from(60),
                        for index in 0..3 {
                            span { key: "{index}", style: "flex:0 0 20px;min-height:10px" }
                        }
                    }
                }
            }
            for (index, step) in [
                SpacingStep::Zero, SpacingStep::Half, SpacingStep::One,
                SpacingStep::OneAndHalf, SpacingStep::Two, SpacingStep::Three,
                SpacingStep::Four, SpacingStep::Five, SpacingStep::Six,
                SpacingStep::Eight, SpacingStep::Ten,
            ].into_iter().enumerate() {
                for prop in 0..8 {
                    HStack { key: "spacing-{index}-{prop}", id: "h-stack-spacing-{index}-{prop}",
                        gap: if prop == 0 { Some(step) } else { None },
                        padding: if prop == 1 { Some(step) } else { Some(SpacingStep::Ten) },
                        padding_inline: if prop == 2 { Some(step) } else { None },
                        padding_inline_start: if prop == 3 { Some(step) } else { None },
                        padding_inline_end: if prop == 4 { Some(step) } else { None },
                        padding_block: if prop == 5 { Some(step) } else { None },
                        padding_block_start: if prop == 6 { Some(step) } else { None },
                        padding_block_end: if prop == 7 { Some(step) } else { None },
                        span { "A" } span { "B" }
                    }
                }
            }
            HStack { id: "h-stack-padding", padding: SpacingStep::Four,
                padding_inline: SpacingStep::OneAndHalf, padding_inline_start: SpacingStep::Zero,
                padding_block_end: SpacingStep::Half, "Logical padding"
            }
            for (name, wrap, is_scrollable) in [
                ("default", None, false),
                ("nowrap", Some(StackWrap::Nowrap), false),
                ("wrap", Some(StackWrap::Wrap), false),
                ("wrap-reverse", Some(StackWrap::WrapReverse), false),
                ("scroll", None, true),
            ] {
                HStack { key: "{name}", id: "h-stack-flow-{name}", wrap, is_scrollable,
                    width: SizeValue::from(72), height: SizeValue::from(64),
                    for label in ["A", "B", "C"] {
                        span { key: "{label}", style: "flex:0 0 32px;height:16px", "{label}" }
                    }
                }
            }
            HStack { id: "h-stack-fill", gap: SpacingStep::Two,
                style: "width:10px;height:20px;max-width:30px;min-height:5px",
                width: SizeValue::from(240), height: SizeValue::from("32px"),
                max_width: SizeValue::from(200), min_height: SizeValue::from(40),
                StackItem { size: StackItemSize::Static, style: "width:48px", "Fixed" }
                StackItem { size: StackItemSize::Fill, "Fill" }
            }
        }
    }
}

#[component]
fn HStackNativeRoot() -> Element {
    let mut is_root_mounted = use_signal(|| false);
    let mut clicks = use_signal(|| 0);
    rsx! {
        h3 { "Native root" }
        HStack {
            as_element: |props: StackRenderProps| rsx! { nav { ..props.attributes, {props.children} } },
            id: "h-stack-native-root", "aria-label": "Example pages", gap: SpacingStep::Two,
            "data-root-mounted": "{is_root_mounted}", "data-clicks": "{clicks}",
            onmounted: move |event| is_root_mounted.set(is_native_root(event)),
            onclick: move |_| clicks += 1,
            a { id: "h-stack-overview", href: "#h-stack-examples", "Overview" }
            a { id: "h-stack-patterns", href: "#h-stack-showcase", "Patterns" }
        }
    }
}

fn is_native_root(event: MountedEvent) -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        event
            .data()
            .downcast::<web_sys::Element>()
            .is_some_and(|node| node.tag_name() == "NAV" && node.id() == "h-stack-native-root")
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        drop(event);
        false
    }
}
