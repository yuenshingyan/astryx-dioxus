use dioxus::core::{ScopeId, consume_context_from_scope};
use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use super::LayerContentBoundary;
use crate::collapsible::CollapsibleGroupPresentationContext;
use crate::radio_list::{RadioListContext, RadioListReasonContext};
use crate::{CollapsibleGroup, CollapsibleGroupDensity, RadioList};

#[component]
fn ScopeProbe(id: String) -> Element {
    let presentation = try_consume_context::<CollapsibleGroupPresentationContext>()
        .map(|context| {
            if (context.0)().is_some() {
                "some"
            } else {
                "none"
            }
        })
        .unwrap_or("missing");
    let membership = try_consume_context::<RadioListContext>()
        .map(|context| {
            if (context.0)().is_some() {
                "some"
            } else {
                "none"
            }
        })
        .unwrap_or("missing");
    let reason_id =
        try_consume_context::<RadioListReasonContext>().and_then(|context| (context.0)());
    let reason = try_consume_context::<RadioListReasonContext>()
        .map(|context| {
            if (context.0)().is_some() {
                "some"
            } else {
                "none"
            }
        })
        .unwrap_or("missing");
    rsx! { output { id, "data-presentation": presentation, "data-membership": membership, "data-reason": reason, "data-reason-id": reason_id } }
}

fn assert_scope(html: &str, id: &str, presentation: &str, membership: &str, reason: &str) {
    let at = html.find(&format!("id=\"{id}\"")).expect("probe ID");
    let start = html[..at].rfind('<').expect("tag start");
    let end = at + html[at..].find('>').expect("tag end");
    let tag = &html[start..=end];
    for (name, value) in [
        ("presentation", presentation),
        ("membership", membership),
        ("reason", reason),
    ] {
        assert!(tag.contains(&format!("data-{name}=\"{value}\"")), "{tag}");
    }
}

#[test]
fn no_provider_differs_from_a_boundary_reset_without_fabricated_owners() {
    let html = render_element(rsx! {
        ScopeProbe { id: "outside" }
        LayerContentBoundary { ScopeProbe { id: "boundary" } }
    });
    assert_scope(&html, "outside", "missing", "missing", "missing");
    assert_scope(&html, "boundary", "none", "none", "none");
}

type Settings = (bool, bool, CollapsibleGroupDensity);

#[component]
fn ReactiveScopes() -> Element {
    let settings =
        use_context_provider(|| Signal::new((true, true, CollapsibleGroupDensity::Compact)));
    let (is_disabled, is_inner_disabled, density) = settings();
    rsx! {
        CollapsibleGroup { has_dividers: true, density,
            RadioList { label: "Outer group", is_disabled, disabled_message: "Outer reason",
                ScopeProbe { id: "outer" }
                LayerContentBoundary {
                    ScopeProbe { id: "layer" }
                    CollapsibleGroup { has_dividers: false,
                        RadioList { label: "Inner group", is_disabled: is_inner_disabled, disabled_message: "Inner reason",
                            ScopeProbe { id: "inner" }
                            LayerContentBoundary { ScopeProbe { id: "deep" } }
                            ScopeProbe { id: "inner-sibling" }
                        }
                    }
                }
                ScopeProbe { id: "outer-sibling" }
            }
        }
    }
}

#[test]
fn membership_reason_and_presentation_reset_together_and_inner_owners_update() {
    let mut dom = VirtualDom::new(ReactiveScopes);
    dom.rebuild_in_place();
    let mut settings = dom.in_runtime(|| {
        consume_context_from_scope::<Signal<Settings>>(ScopeId::APP).expect("settings")
    });
    for (is_disabled, is_inner_disabled, density) in [
        (false, true, CollapsibleGroupDensity::Spacious),
        (true, false, CollapsibleGroupDensity::Balanced),
        (true, true, CollapsibleGroupDensity::Compact),
        (false, false, CollapsibleGroupDensity::Balanced),
    ] {
        dom.in_runtime(|| settings.set((is_disabled, is_inner_disabled, density)));
        for _ in 0..4 {
            dom.render_immediate_to_vec();
        }
        let html = render(&dom);
        for (id, is_expected_disabled, sibling, message) in [
            ("outer", is_disabled, "outer-sibling", "Outer reason"),
            ("inner", is_inner_disabled, "inner-sibling", "Inner reason"),
        ] {
            for probe in [id, sibling] {
                assert_scope(
                    &html,
                    probe,
                    "some",
                    "some",
                    if is_expected_disabled { "some" } else { "none" },
                );
            }
            let exact_id = reason_id(&html, id);
            assert_eq!(exact_id.is_some(), is_expected_disabled);
            assert_eq!(exact_id, reason_id(&html, sibling));
            if let Some(exact_id) = exact_id {
                let at = html
                    .find(&format!(" id=\"{exact_id}\""))
                    .expect("actual tooltip element");
                let content = html[at..]
                    .split_once('>')
                    .expect("tooltip tag")
                    .1
                    .split_once("</div>")
                    .expect("tooltip end")
                    .0;
                assert_eq!(content, message);
            }
        }
        if is_disabled && is_inner_disabled {
            assert_ne!(reason_id(&html, "outer"), reason_id(&html, "inner"));
        }
        for id in ["layer", "deep"] {
            assert_scope(&html, id, "none", "none", "none");
            assert_eq!(reason_id(&html, id), None);
        }
    }
}

fn reason_id<'a>(html: &'a str, id: &str) -> Option<&'a str> {
    let at = html.find(&format!("id=\"{id}\""))?;
    let start = html[..at].rfind('<')?;
    let end = at + html[at..].find('>')?;
    html[start..=end]
        .split_once("data-reason-id=\"")?
        .1
        .split('"')
        .next()
}
