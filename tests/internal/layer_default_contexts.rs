use dioxus::core::{ScopeId, consume_context_from_scope};
use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use super::LayerContentBoundary;
use crate::layout::layout_divider_context::LayoutDividerContext;
use crate::metadata_list::metadata_list_context::MetadataListContext;
use crate::{
    Layout, LayoutFooter, LayoutHeader, MetadataList, MetadataListItem, MetadataListOrientation,
};

#[component]
fn RawDefaults(id: String) -> Element {
    let divider = try_consume_context::<LayoutDividerContext>()
        .map(|context| format!("{:?}", (context.0)()))
        .unwrap_or_else(|| "missing".into());
    let metadata = try_consume_context::<MetadataListContext>()
        .map(|context| format!("{:?}", (context.is_stacked)()))
        .unwrap_or_else(|| "missing".into());
    rsx! { output { id, "data-divider": divider, "data-metadata": metadata } }
}

#[test]
fn boundary_restores_absence_instead_of_concrete_false_defaults() {
    let html = render_element(rsx! {
        Layout { default_has_dividers: true,
            MetadataList { orientation: MetadataListOrientation::Horizontal,
                LayerContentBoundary { RawDefaults { id: "boundary-defaults" } }
            }
        }
    });
    assert!(html.contains("data-divider=\"None\""), "{html}");
    assert!(html.contains("data-metadata=\"None\""), "{html}");
}

fn tag<'a>(html: &'a str, id: &str) -> &'a str {
    let at = html.find(&format!("id=\"{id}\"")).expect("probe ID");
    let start = html[..at].rfind('<').expect("tag start");
    let end = at + html[at..].find('>').expect("tag end");
    &html[start..=end]
}

fn assert_raw(html: &str, id: &str, divider: &str, metadata: &str) {
    let current = tag(html, id);
    assert!(
        current.contains(&format!("data-divider=\"{divider}\"")),
        "{current}"
    );
    assert!(
        current.contains(&format!("data-metadata=\"{metadata}\"")),
        "{current}"
    );
}

#[test]
fn omitted_layout_preserves_absence_while_real_metadata_preserves_concrete_false() {
    let html = render_element(rsx! {
        RawDefaults { id: "outside" }
        Layout {
            RawDefaults { id: "omitted" }
            MetadataList { RawDefaults { id: "concrete-false" } }
        }
    });
    assert_raw(&html, "outside", "missing", "missing");
    assert_raw(&html, "omitted", "None", "missing");
    assert_raw(&html, "concrete-false", "None", "Some(false)");
}

type Settings = (Option<bool>, MetadataListOrientation);

#[component]
fn ReactiveOwners() -> Element {
    let settings =
        use_context_provider(|| Signal::new((Some(true), MetadataListOrientation::Horizontal)));
    let (divider, orientation) = settings();
    rsx! {
        Layout { default_has_dividers: divider,
            MetadataList { orientation,
                RawDefaults { id: "outer" }
                Layout { RawDefaults { id: "inherited" } }
                LayerContentBoundary {
                    RawDefaults { id: "boundary" }
                    Layout { RawDefaults { id: "omitted-in-layer" } }
                    Layout { default_has_dividers: false, RawDefaults { id: "false-in-layer" } }
                    Layout { default_has_dividers: true, RawDefaults { id: "true-in-layer" } }
                    MetadataList { RawDefaults { id: "metadata-in-layer" } }
                    LayerContentBoundary { RawDefaults { id: "nested-boundary" } }
                    Layout { default_has_dividers: divider,
                        MetadataList { orientation,
                            RawDefaults { id: "inner-owned" }
                            LayerContentBoundary { RawDefaults { id: "reset-inside-inner" } }
                            RawDefaults { id: "inner-sibling" }
                        }
                    }
                }
                RawDefaults { id: "sibling" }
            }
        }
    }
}

#[test]
fn reactive_whole_defaults_keep_parent_siblings_and_inner_owners_independent() {
    let mut dom = VirtualDom::new(ReactiveOwners);
    dom.rebuild_in_place();
    let mut settings = dom.in_runtime(|| {
        consume_context_from_scope::<Signal<Settings>>(ScopeId::APP).expect("settings")
    });
    for (divider, orientation, expected, stacked) in [
        (
            Some(false),
            MetadataListOrientation::Vertical,
            "Some(false)",
            "Some(false)",
        ),
        (
            None,
            MetadataListOrientation::Horizontal,
            "None",
            "Some(true)",
        ),
        (
            Some(true),
            MetadataListOrientation::Vertical,
            "Some(true)",
            "Some(false)",
        ),
    ] {
        dom.in_runtime(|| settings.set((divider, orientation)));
        for _ in 0..4 {
            dom.render_immediate_to_vec();
        }
        let html = render(&dom);
        for id in ["outer", "inherited", "sibling"] {
            assert_raw(&html, id, expected, stacked);
        }
        for id in ["boundary", "omitted-in-layer", "nested-boundary"] {
            assert_raw(&html, id, "None", "None");
        }
        assert_raw(&html, "false-in-layer", "Some(false)", "None");
        assert_raw(&html, "true-in-layer", "Some(true)", "None");
        assert_raw(&html, "metadata-in-layer", "None", "Some(false)");
        for id in ["inner-owned", "inner-sibling"] {
            assert_raw(&html, id, expected, stacked);
        }
        assert_raw(&html, "reset-inside-inner", "None", "None");
    }
}

#[component]
fn LiveAncestor() -> Element {
    let settings = use_context_provider(|| Signal::new((true, Some(false))));
    let (ancestor, own) = settings();
    rsx! {
        Layout { default_has_dividers: ancestor,
            Layout { default_has_dividers: own,
                header: rsx! { LayoutHeader { id: "forwarded-header", "Header" } },
                footer: rsx! { LayoutFooter { id: "forwarded-footer", "Footer" } },
                RawDefaults { id: "forwarded" }
            }
        }
    }
}

#[test]
fn explicit_to_omitted_reactivates_live_ancestor_forwarding() {
    let mut dom = VirtualDom::new(LiveAncestor);
    dom.rebuild_in_place();
    let mut settings = dom.in_runtime(|| {
        consume_context_from_scope::<Signal<(bool, Option<bool>)>>(ScopeId::APP).expect("settings")
    });
    for (ancestor, own) in [
        (true, Some(false)),
        (false, None),
        (true, None),
        (false, Some(true)),
        (true, None),
        (false, None),
        (true, Some(false)),
        (true, None),
    ] {
        dom.in_runtime(|| settings.set((ancestor, own)));
        for _ in 0..4 {
            dom.render_immediate_to_vec();
        }
        let expected = own.unwrap_or(ancestor);
        let html = render(&dom);
        assert_raw(&html, "forwarded", &format!("Some({expected})"), "missing");
        for id in ["forwarded-header", "forwarded-footer"] {
            assert_eq!(
                tag(&html, id).contains("data-divider=\"true\""),
                expected,
                "{html}"
            );
        }
    }
}

#[component]
fn DirectOwners() -> Element {
    use_context_provider(|| LayoutDividerContext(Signal::new(None)));
    use_context_provider(|| MetadataListContext {
        is_stacked: Signal::new(None),
    });
    rsx! {
        RawDefaults { id: "direct" }
        LayoutHeader { id: "header-auto", "Automatic header" }
        LayoutFooter { id: "footer-auto", "Automatic footer" }
        LayoutHeader { id: "header-explicit-false", has_divider: false, "Explicit off" }
        LayoutFooter { id: "footer-explicit-true", has_divider: true, "Explicit on" }
        MetadataListItem { label: "Direct item", test_id: "direct-item", "Value" }
    }
}

#[test]
fn real_consumers_subscribe_to_nullable_values_and_keep_explicit_precedence() {
    let mut dom = VirtualDom::new(DirectOwners);
    dom.rebuild_in_place();
    let (mut divider, mut metadata) = dom.in_runtime(|| {
        (
            consume_context_from_scope::<LayoutDividerContext>(ScopeId::APP)
                .expect("divider")
                .0,
            consume_context_from_scope::<MetadataListContext>(ScopeId::APP)
                .expect("metadata")
                .is_stacked,
        )
    });
    for (value, expected, is_enabled) in [
        (Some(false), "Some(false)", false),
        (Some(true), "Some(true)", true),
        (None, "None", false),
        (Some(true), "Some(true)", true),
    ] {
        dom.in_runtime(|| {
            divider.set(value);
            metadata.set(value);
        });
        dom.render_immediate_to_vec();
        let html = render(&dom);
        assert_raw(&html, "direct", expected, expected);
        for id in ["header-auto", "footer-auto"] {
            assert_eq!(
                tag(&html, id).contains("data-divider=\"true\""),
                is_enabled,
                "{html}"
            );
        }
        assert!(!tag(&html, "header-explicit-false").contains("data-divider="));
        assert!(tag(&html, "footer-explicit-true").contains("data-divider=\"true\""));
        assert_eq!(
            html.contains("astryx-metadata-list-item--stacked"),
            is_enabled,
            "{html}"
        );
        assert_eq!(
            html.contains("data-testid=\"direct-item-label\""),
            !is_enabled,
            "{html}"
        );
    }
}
