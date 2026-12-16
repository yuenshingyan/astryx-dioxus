use std::cell::Cell;

use astryx_dioxus::{
    ButtonEnvironment, ButtonEnvironmentProvider, ButtonGroup, ButtonSizeContext, ElementSize,
    IconDefaultSizeContext, IconDefaultSizeProvider, IconSize, LayerContentBoundary, SizeContext,
    SizeProvider, use_button_environment, use_icon_size, use_size,
};
use dioxus::core::{ScopeId, consume_context_from_scope};
use dioxus::prelude::*;
use dioxus_ssr::render;

#[path = "../examples/showcase/size_context.rs"]
mod source_showcase;

thread_local! {
    static MOUNTS: Cell<usize> = const { Cell::new(0) };
}

#[component]
fn Probe(
    id: String,
    #[props(default)] size: Option<ElementSize>,
    #[props(default)] icon: Option<IconSize>,
) -> Element {
    use_hook(|| MOUNTS.set(MOUNTS.get() + 1));
    let inherited_size = try_consume_context::<SizeContext>().and_then(|context| (context.0)());
    let inherited_icon =
        try_consume_context::<IconDefaultSizeContext>().and_then(|context| (context.0)());
    let resolved_size = use_size(size);
    let resolved_icon = use_icon_size(icon);
    rsx! {
        output { id,
            "data-size": inherited_size.map_or("none", ElementSize::as_str),
            "data-icon": inherited_icon.map_or("none", IconSize::as_str),
            "data-custom-size": inherited_size.unwrap_or(ElementSize::Large).as_str(),
            "data-custom-icon": inherited_icon.unwrap_or(IconSize::Small).as_str(),
            "data-resolved-size": resolved_size.as_str(),
            "data-resolved-icon": resolved_icon.as_str(),
        }
    }
}

fn tag<'a>(html: &'a str, id: &str) -> &'a str {
    let at = html.find(&format!("id=\"{id}\"")).expect("probe ID");
    let start = html[..at].rfind('<').expect("opening tag");
    let end = at + html[at..].find('>').expect("tag end");
    &html[start..=end]
}

fn assert_sizes(html: &str, id: &str, size: &str, icon: &str) {
    let tag = tag(html, id);
    assert!(tag.contains(&format!("data-size=\"{size}\"")), "{tag}");
    assert!(tag.contains(&format!("data-icon=\"{icon}\"")), "{tag}");
}

#[test]
fn actual_showcase_exposes_absence_without_losing_medium_helper_fallbacks() {
    let mut dom = VirtualDom::new(source_showcase::SizeContextExamples);
    dom.rebuild_in_place();
    let html = render(&dom);
    let outside = tag(&html, "nullable-sizing-outside");
    assert!(outside.contains("data-size-provider=\"false\""));
    assert!(outside.contains("data-icon-provider=\"false\""));
    for id in ["nullable-sizing-boundary", "nullable-sizing-nested"] {
        let current = tag(&html, id);
        for attribute in [
            "data-size-provider=\"true\"",
            "data-icon-provider=\"true\"",
            "data-inherited-size=\"none\"",
            "data-inherited-icon=\"none\"",
            "data-consumer-size=\"lg\"",
            "data-consumer-icon=\"sm\"",
            "data-resolved-size=\"md\"",
            "data-resolved-icon=\"md\"",
        ] {
            assert!(current.contains(attribute), "{current}");
        }
    }
    let direct = tag(&html, "nullable-sizing-direct");
    assert!(direct.contains("data-inherited-size=\"md\""));
    assert!(
        direct.contains("data-consumer-size=\"md\""),
        "Some(Medium) is not None"
    );
    assert!(direct.contains("data-inherited-icon=\"md\""));
}

#[component]
fn SizeHelperOnly() -> Element {
    let size = use_size(None);
    rsx! { output { id: "size-helper-only", "data-value": size.as_str() } }
}

#[component]
fn IconHelperOnly() -> Element {
    let icon = use_icon_size(None);
    rsx! { output { id: "icon-helper-only", "data-value": icon.as_str() } }
}

#[component]
fn DirectContexts() -> Element {
    use_context_provider(|| SizeContext(Signal::new(Some(ElementSize::Small))));
    use_context_provider(|| IconDefaultSizeContext(Signal::new(Some(IconSize::Large))));
    rsx! {
        Probe { id: "direct" }
        Probe { id: "explicit", size: ElementSize::Large, icon: IconSize::ExtraSmall }
        SizeHelperOnly {}
        IconHelperOnly {}
    }
}

#[test]
fn direct_public_signals_and_alias_support_live_some_none_transitions() {
    MOUNTS.set(0);
    let mut dom = VirtualDom::new(DirectContexts);
    dom.rebuild_in_place();
    let (mut size, mut icon) = dom.in_runtime(|| {
        let alias: ButtonSizeContext =
            consume_context_from_scope::<SizeContext>(ScopeId::APP).expect("size context");
        (
            alias.0,
            consume_context_from_scope::<IconDefaultSizeContext>(ScopeId::APP)
                .expect("icon context")
                .0,
        )
    });
    for (value, icon_value, expected, expected_icon) in [
        (None, Some(IconSize::Large), "none", "lg"),
        (Some(ElementSize::Medium), None, "md", "none"),
        (None, None, "none", "none"),
        (
            Some(ElementSize::Large),
            Some(IconSize::ExtraSmall),
            "lg",
            "xsm",
        ),
    ] {
        dom.in_runtime(|| {
            size.set(value);
            icon.set(icon_value);
        });
        dom.render_immediate_to_vec();
        let html = render(&dom);
        assert_sizes(&html, "direct", expected, expected_icon);
        let direct = tag(&html, "direct");
        assert!(direct.contains(&format!(
            "data-custom-size=\"{}\"",
            value.unwrap_or(ElementSize::Large).as_str()
        )));
        assert!(direct.contains(&format!(
            "data-custom-icon=\"{}\"",
            icon_value.unwrap_or(IconSize::Small).as_str()
        )));
        assert!(direct.contains(&format!(
            "data-resolved-size=\"{}\"",
            value.unwrap_or_default().as_str()
        )));
        assert!(direct.contains(&format!(
            "data-resolved-icon=\"{}\"",
            icon_value.unwrap_or_default().as_str()
        )));
        assert!(tag(&html, "size-helper-only").contains(&format!(
            "data-value=\"{}\"",
            value.unwrap_or_default().as_str()
        )));
        assert!(tag(&html, "icon-helper-only").contains(&format!(
            "data-value=\"{}\"",
            icon_value.unwrap_or_default().as_str()
        )));
        let explicit = tag(&html, "explicit");
        assert!(explicit.contains("data-resolved-size=\"lg\""));
        assert!(explicit.contains("data-resolved-icon=\"xsm\""));
        assert_eq!(MOUNTS.get(), 2, "signal writes must not remount consumers");
    }
}

#[component]
fn ReactiveProviders() -> Element {
    let settings = use_context_provider(|| {
        Signal::new((
            ElementSize::Small,
            IconSize::Large,
            ElementSize::Large,
            IconSize::Small,
        ))
    });
    let (outer, outer_icon, inner, inner_icon) = settings();
    rsx! {
        SizeProvider { size: outer,
            IconDefaultSizeProvider { size: outer_icon,
                Probe { id: "outer" }
                LayerContentBoundary {
                    Probe { id: "boundary" }
                    SizeProvider { size: inner,
                        IconDefaultSizeProvider { size: inner_icon,
                            Probe { id: "inner" }
                            LayerContentBoundary { Probe { id: "nested" } }
                        }
                    }
                }
                Probe { id: "sibling" }
            }
        }
    }
}

#[test]
fn parent_updates_remain_isolated_and_inner_providers_remain_live() {
    MOUNTS.set(0);
    let mut dom = VirtualDom::new(ReactiveProviders);
    dom.rebuild_in_place();
    let mut settings = dom.in_runtime(|| {
        consume_context_from_scope::<Signal<(ElementSize, IconSize, ElementSize, IconSize)>>(
            ScopeId::APP,
        )
        .expect("settings")
    });
    for value in [
        (
            ElementSize::Large,
            IconSize::Small,
            ElementSize::Large,
            IconSize::Small,
        ),
        (
            ElementSize::Large,
            IconSize::Small,
            ElementSize::Small,
            IconSize::Large,
        ),
        (
            ElementSize::Medium,
            IconSize::ExtraSmall,
            ElementSize::Medium,
            IconSize::Medium,
        ),
    ] {
        dom.in_runtime(|| settings.set(value));
        for _ in 0..4 {
            dom.render_immediate_to_vec();
        }
        let html = render(&dom);
        for id in ["outer", "sibling"] {
            assert_sizes(&html, id, value.0.as_str(), value.1.as_str());
        }
        assert_sizes(&html, "inner", value.2.as_str(), value.3.as_str());
        for id in ["boundary", "nested"] {
            assert_sizes(&html, id, "none", "none");
        }
        assert_eq!(MOUNTS.get(), 5);
        assert!(
            !html.contains("<div"),
            "providers and boundaries remain headless"
        );
    }
}

#[component]
fn EmptyContexts() -> Element {
    use_context_provider(|| SizeContext(Signal::new(None)));
    use_context_provider(|| IconDefaultSizeContext(Signal::new(None)));
    rsx! { Probe { id: "empty-owner" } }
}

#[test]
fn direct_none_shadows_concrete_ancestors_instead_of_falling_through() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            SizeProvider { size: ElementSize::Large,
                IconDefaultSizeProvider { size: IconSize::Large,
                    EmptyContexts {}
                    Probe { id: "concrete-sibling" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_sizes(&html, "empty-owner", "none", "none");
    assert_sizes(&html, "concrete-sibling", "lg", "lg");
    let empty = tag(&html, "empty-owner");
    assert!(empty.contains("data-resolved-size=\"md\""));
    assert!(empty.contains("data-resolved-icon=\"md\""));
    assert!(empty.contains("data-custom-size=\"lg\""));
    assert!(empty.contains("data-custom-icon=\"sm\""));
}

#[component]
fn LegacyProbe(id: String) -> Element {
    let size = use_size(None);
    let environment = use_button_environment();
    rsx! { output { id, "data-size": size.as_str(), "data-grouped": environment.is_grouped.to_string() } }
}

#[component]
fn LegacyTransitions() -> Element {
    use_context_provider(|| SizeContext(Signal::new(Some(ElementSize::Large))));
    rsx! {
        ButtonEnvironmentProvider { environment: ButtonEnvironment::default(), LegacyProbe { id: "adapter" } }
        ButtonGroup { label: "Outer sizing group", LegacyProbe { id: "group" } }
        LayerContentBoundary {
            ButtonEnvironmentProvider { environment: ButtonEnvironment::default(), LegacyProbe { id: "layer-adapter" } }
            ButtonGroup { label: "Inner sizing group", LegacyProbe { id: "layer-group" } }
        }
    }
}

#[test]
fn legacy_adapters_and_real_groups_preserve_nullable_layer_isolation() {
    let mut dom = VirtualDom::new(LegacyTransitions);
    dom.rebuild_in_place();
    let mut size = dom.in_runtime(|| {
        consume_context_from_scope::<SizeContext>(ScopeId::APP)
            .expect("root size")
            .0
    });
    for value in [None, Some(ElementSize::Small), Some(ElementSize::Large)] {
        dom.in_runtime(|| size.set(value));
        for _ in 0..4 {
            dom.render_immediate_to_vec();
        }
        let html = render(&dom);
        for (id, expected, is_grouped) in [
            ("adapter", value.unwrap_or_default(), false),
            ("group", value.unwrap_or_default(), true),
            ("layer-adapter", ElementSize::Medium, false),
            ("layer-group", ElementSize::Medium, true),
        ] {
            let current = tag(&html, id);
            assert!(
                current.contains(&format!("data-size=\"{}\"", expected.as_str())),
                "{current}"
            );
            assert!(
                current.contains(&format!("data-grouped=\"{is_grouped}\"")),
                "{current}"
            );
        }
    }
}
