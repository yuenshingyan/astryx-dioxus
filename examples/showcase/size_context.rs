use astryx_dioxus::{
    Button, ElementSize, Icon, IconDefaultSizeContext, IconDefaultSizeProvider, IconSize,
    LayerContentBoundary, SizeContext, SizeProvider, use_icon_size, use_size,
};
use dioxus::prelude::*;

#[component]
fn DirectSizingOwner(
    size: Option<ElementSize>,
    icon: Option<IconSize>,
    children: Element,
) -> Element {
    let mut size_context = use_context_provider(|| SizeContext(Signal::new(size)));
    let mut icon_context = use_context_provider(|| IconDefaultSizeContext(Signal::new(icon)));
    if *size_context.0.peek() != size {
        size_context.0.set(size);
    }
    if *icon_context.0.peek() != icon {
        icon_context.0.set(icon);
    }
    children
}

#[component]
fn SizingProbe(id: String) -> Element {
    let size_context = try_consume_context::<SizeContext>();
    let icon_context = try_consume_context::<IconDefaultSizeContext>();
    let inherited_size = size_context.and_then(|context| (context.0)());
    let inherited_icon = icon_context.and_then(|context| (context.0)());
    let resolved_size = use_size(None);
    let resolved_icon = use_icon_size(None);
    rsx! {
        div {
            id,
            "data-size-provider": size_context.is_some().to_string(),
            "data-icon-provider": icon_context.is_some().to_string(),
            "data-inherited-size": inherited_size.map_or("none", ElementSize::as_str),
            "data-inherited-icon": inherited_icon.map_or("none", IconSize::as_str),
            "data-consumer-size": inherited_size.unwrap_or(ElementSize::Large).as_str(),
            "data-consumer-icon": inherited_icon.unwrap_or(IconSize::Small).as_str(),
            "data-resolved-size": resolved_size.as_str(),
            "data-resolved-icon": resolved_icon.as_str(),
            p { "Inherited size: {inherited_size:?}; icon: {inherited_icon:?}" }
            Button { label: "Sizing action" }
            Icon { icon: rsx! { svg { view_box: "0 0 24 24", circle { cx: "12", cy: "12", r: "8" } } } }
        }
    }
}

/// Integration fixture: distinct owners retain their own values and lifetimes.
#[component]
pub fn SizeContextExamples() -> Element {
    let mut outer_size = use_signal(|| ElementSize::Small);
    let mut outer_icon = use_signal(|| IconSize::Large);
    let mut inner_size = use_signal(|| ElementSize::Large);
    let mut inner_icon = use_signal(|| IconSize::Small);
    let mut direct_size = use_signal(|| Some(ElementSize::Medium));
    let mut direct_icon = use_signal(|| Some(IconSize::Medium));
    rsx! {
        section { id: "nullable-sizing-examples",
            h2 { "Layer sizing — absence is not Medium" }
            p { "A layer clears inherited defaults. Inner providers and explicit sizes remain independent." }
            Button { id: "nullable-sizing-outer", label: "Change outer sizes", onclick: move |_| {
                outer_size.set(ElementSize::Large); outer_icon.set(IconSize::Small);
            } }
            Button { id: "nullable-sizing-inner", label: "Change inner sizes", onclick: move |_| {
                inner_size.set(ElementSize::Small); inner_icon.set(IconSize::Large);
            } }
            Button { id: "nullable-sizing-clear-size", label: "Clear direct control size", onclick: move |_| direct_size.set(None) }
            Button { id: "nullable-sizing-clear-icon", label: "Clear direct icon size", onclick: move |_| direct_icon.set(None) }
            Button { id: "nullable-sizing-restore", label: "Restore direct sizes", onclick: move |_| {
                direct_size.set(Some(ElementSize::Large)); direct_icon.set(Some(IconSize::ExtraSmall));
            } }
            SizingProbe { id: "nullable-sizing-outside" }
            SizeProvider { size: outer_size(),
                IconDefaultSizeProvider { size: outer_icon(),
                    SizingProbe { id: "nullable-sizing-inherited" }
                    LayerContentBoundary {
                        input { id: "nullable-sizing-input", aria_label: "Retained sizing draft" }
                        SizingProbe { id: "nullable-sizing-boundary" }
                        SizeProvider { size: inner_size(),
                            IconDefaultSizeProvider { size: inner_icon(),
                                SizingProbe { id: "nullable-sizing-inner-probe" }
                                LayerContentBoundary { SizingProbe { id: "nullable-sizing-nested" } }
                            }
                        }
                        DirectSizingOwner { size: direct_size(), icon: direct_icon(),
                            SizingProbe { id: "nullable-sizing-direct" }
                        }
                    }
                    SizingProbe { id: "nullable-sizing-sibling" }
                }
            }
        }
    }
}
