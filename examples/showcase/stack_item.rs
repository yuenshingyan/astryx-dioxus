use dioxus::prelude::*;

use astryx_dioxus::{
    Card, HStack, InternationalizationProvider, MessagesByLocale, SizeValue, SpacingStep,
    StackCrossAlignment, StackItem, StackItemCrossAlignSelf, StackItemRoot, StackItemSize,
    StackRenderProps, Text, TextColor, TextType, VStack,
};

fn mark_mounted_root(_event: MountedEvent) {
    // Mark the callback's element directly, not a node found by the caller ID.
    #[cfg(target_arch = "wasm32")]
    if let Some(element) = _event.data().downcast::<web_sys::Element>() {
        let _ = element.set_attribute("data-stack-item-mounted", "true");
    }
}

#[component]
fn StackItemScrollExamples() -> Element {
    let mut is_tall = use_signal(|| true);
    let mut is_scrollable = use_signal(|| true);
    let mut is_present = use_signal(|| true);
    let mut is_french = use_signal(|| true);
    let messages: MessagesByLocale = [(
        "fr".into(),
        [("@astryx.scrollRegion.label".into(), "Contenu".into())].into(),
    )]
    .into();
    rsx! {
        h3 { "Scrollable item" }
        button { id: "stack-item-toggle-overflow", onclick: move |_| is_tall.toggle(), "Toggle overflow" }
        button { id: "stack-item-toggle-scrollable", onclick: move |_| is_scrollable.toggle(), "Toggle scrolling" }
        button { id: "stack-item-toggle-present", onclick: move |_| is_present.toggle(), "Toggle scroll item" }
        button { id: "stack-item-toggle-locale", onclick: move |_| is_french.toggle(), "Switch region locale" }
        InternationalizationProvider { locale: if is_french() { "fr" } else { "en-US" }, messages,
            VStack { height: SizeValue::from(100),
                if is_present() {
                    StackItem { id: "stack-item-scroll", size: StackItemSize::Fill, is_scrollable: is_scrollable(),
                        attributes: vec![onmounted(mark_mounted_root)],
                        div { style: if is_tall() { "height:240px" } else { "height:24px" }, "Content" }
                    }
                }
            }
            VStack { height: SizeValue::from(100),
                StackItem { id: "stack-item-scroll-default", size: StackItemSize::Fill,
                    div { style: "height:240px", "Scrolling off by default" }
                }
            }
            VStack { height: SizeValue::from(48),
                StackItem { id: "stack-item-scroll-explicit", size: StackItemSize::Fill, is_scrollable: true,
                    scroll_label: "Content",
                    div { style: "height:100px", "Explicit fallback override" }
                }
            }
            HStack { width: SizeValue::from(160),
                StackItem { id: "stack-item-scroll-span", root: StackItemRoot::Span, size: StackItemSize::Fill,
                    is_scrollable: true, "aria-label": "Wide items", attributes: vec![onmounted(mark_mounted_root)],
                    span { style: "display:block;width:280px", "Wide content" }
                }
            }
            StackItem { id: "stack-item-scroll-article", is_scrollable: true, style: "height:48px",
                attributes: vec![onmounted(mark_mounted_root)],
                root: StackItemRoot::Custom(Callback::new(|props: StackRenderProps| rsx! { article { ..props.attributes, {props.children} } })),
                div { style: "height:100px", "Native article" }
            }
        }
    }
}

/// Pinned StackItem patterns and focused layout and overflow probes.
#[component]
pub fn StackItemExamples() -> Element {
    rsx! {
        section { id: "stack-item-examples", "data-astryx-theme": "neutral",
            h2 { "Stack Item" }
            for (id, title, max_width, labels) in [
                ("stack-item-showcase", "StackItem", 500, &["Static Width", "Fills remaining space", "Static Width"][..]),
                ("stack-item-fill", "StackItem — Fill", 400, &["Static", "Fills remaining space"][..]),
            ] {
                h3 { key: "{id}", "{title}" }
                HStack { id, gap: SpacingStep::Three, v_align: StackCrossAlignment::Center,
                    width: SizeValue::from("100%"), max_width: SizeValue::from(max_width),
                    for (index, label) in labels.iter().enumerate() {
                        StackItem { key: "{index}", size: if index == 1 { StackItemSize::Fill } else { StackItemSize::Static },
                            Card { padding: SpacingStep::Three,
                                Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "{label}" }
                            }
                        }
                    }
                }
            }
            h3 { "Logo, content, and actions" }
            HStack { id: "stack-item-source-example", gap: SpacingStep::Two,
                StackItem { size: StackItemSize::Static, "Logo" }
                StackItem { size: StackItemSize::Fill, "Content" }
                StackItem { size: StackItemSize::Static, "Actions" }
            }
            h3 { "Cross-axis alignment" }
            VStack { id: "stack-item-align", h_align: StackCrossAlignment::Center, width: SizeValue::from(240),
                span { "Unwrapped child" }
                for (align, label) in [
                    (StackItemCrossAlignSelf::Start, "Start"),
                    (StackItemCrossAlignSelf::Center, "Center"),
                    (StackItemCrossAlignSelf::End, "End"),
                    (StackItemCrossAlignSelf::Stretch, "Stretch"),
                ] {
                    StackItem { key: "{label}", cross_align_self: align, "{label}" }
                }
            }
            StackItemScrollExamples {}
        }
    }
}
