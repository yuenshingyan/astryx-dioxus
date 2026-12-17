use std::time::Duration;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    ContainerRevealOptions, ContainerRevealProps, ContainerRevealState, ContentRevealOptions,
    ContentRevealVisibility, UseContainerRevealOptions, use_container_reveal,
};

#[path = "../examples/showcase/use_container_reveal.rs"]
mod showcase;
use showcase::UseContainerRevealExamples;

#[test]
fn enabled_by_default_and_disabled_ignores_every_option() {
    assert!(UseContainerRevealOptions::default().is_enabled);
    let disabled = use_container_reveal(UseContainerRevealOptions { is_enabled: false });
    for state in [
        None,
        Some(ContainerRevealState::Active),
        Some(ContainerRevealState::Inactive),
    ] {
        assert_eq!(
            disabled.get_container_props(ContainerRevealOptions {
                force_state: state,
                hover_delay: Duration::MAX
            }),
            ContainerRevealProps::default()
        );
    }
    for force_visibility in [
        None,
        Some(ContentRevealVisibility::Shown),
        Some(ContentRevealVisibility::Hidden),
    ] {
        for is_reveal_inverted in [false, true] {
            for is_layout_preserved in [false, true] {
                assert_eq!(
                    disabled.get_content_reveal_props(ContentRevealOptions {
                        is_reveal_inverted,
                        is_layout_preserved,
                        force_visibility
                    }),
                    ContainerRevealProps::default()
                );
            }
        }
    }
}

#[test]
fn getters_follow_options_when_recreated_in_both_directions() {
    for is_enabled in [true, false, true] {
        let hook = use_container_reveal(UseContainerRevealOptions { is_enabled });
        assert_eq!(
            hook.get_container_props(ContainerRevealOptions::default())
                .class
                .is_some(),
            is_enabled
        );
        assert_eq!(
            hook.get_content_reveal_props(ContentRevealOptions::default())
                .class
                .is_some(),
            is_enabled
        );
    }
}

#[test]
fn all_three_container_states_and_twelve_content_choices_compose() {
    let hook = use_container_reveal(UseContainerRevealOptions::default());
    let classes: Vec<_> = [
        None,
        Some(ContainerRevealState::Active),
        Some(ContainerRevealState::Inactive),
    ]
    .into_iter()
    .map(|force_state| {
        hook.get_container_props(ContainerRevealOptions {
            force_state,
            ..ContainerRevealOptions::default()
        })
        .class
    })
    .collect();
    assert!(classes.iter().all(Option::is_some));
    assert_ne!(classes[0], classes[1]);
    assert_ne!(classes[1], classes[2]);
    assert_ne!(classes[0], classes[2]);
    let mut content = Vec::new();
    for is_reveal_inverted in [false, true] {
        for is_layout_preserved in [false, true] {
            for force_visibility in [
                None,
                Some(ContentRevealVisibility::Shown),
                Some(ContentRevealVisibility::Hidden),
            ] {
                let props = hook.get_content_reveal_props(ContentRevealOptions {
                    is_reveal_inverted,
                    is_layout_preserved,
                    force_visibility,
                });
                assert!(props.class.is_some());
                assert!(props.style.is_none());
                assert!(!content.contains(&props.class));
                content.push(props.class);
            }
        }
    }
    assert_eq!(content.len(), 12);
}

#[test]
fn duration_is_nonnegative_and_zero_needs_no_inline_override() {
    let hook = use_container_reveal(UseContainerRevealOptions::default());
    assert!(
        hook.get_container_props(ContainerRevealOptions::default())
            .style
            .is_none()
    );
    for force_state in [
        None,
        Some(ContainerRevealState::Inactive),
        Some(ContainerRevealState::Active),
    ] {
        let props = hook.get_container_props(ContainerRevealOptions {
            force_state,
            hover_delay: Duration::from_millis(120),
        });
        assert!(
            props
                .style
                .as_deref()
                .is_some_and(|style| style.ends_with(":120ms"))
        );
    }
    let props = hook.get_container_props(ContainerRevealOptions {
        hover_delay: Duration::MAX,
        ..ContainerRevealOptions::default()
    });
    let style = props.style.unwrap_or_default();
    let (_, value) = style.split_once(':').unwrap();
    let milliseconds = value.strip_suffix("ms").unwrap().parse::<f64>().unwrap();
    assert!(milliseconds.is_finite() && milliseconds > 0.0);
}

#[test]
fn ssr_keeps_concealed_content_mounted_without_hidden_semantics() {
    fn app() -> Element {
        let hook = use_container_reveal(UseContainerRevealOptions::default());
        let container = hook.get_container_props(ContainerRevealOptions::default());
        let content = hook.get_content_reveal_props(ContentRevealOptions {
            force_visibility: Some(ContentRevealVisibility::Hidden),
            ..ContentRevealOptions::default()
        });
        rsx! { div { class: container.class, style: container.style,
            span { class: content.class, style: content.style, button { r#type: "button", "Edit document" } }
        } }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("Edit document") && html.contains("<button"),
        "{html}"
    );
    for forbidden in [
        " hidden=",
        "aria-hidden",
        " inert",
        "display:none",
        "tabindex=\"-1\"",
    ] {
        assert!(!html.contains(forbidden), "{html}");
    }
}

#[test]
fn named_template_uses_three_file_rows_and_six_distinct_named_commands() {
    fn app() -> Element {
        rsx! { UseContainerRevealExamples {} }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("useContainerReveal — Reveal-on-hover Row Actions"));
    assert_eq!(html.matches("Edited 2 hours ago").count(), 3);
    for file in ["report.pdf", "budget.xlsx", "notes.txt"] {
        assert_eq!(
            html.matches(&format!("data-reveal-file=\"{file}\""))
                .count(),
            1
        );
        for verb in ["Edit", "Delete"] {
            assert!(
                html.contains(&format!("aria-label=\"{verb} {file}\"")),
                "{html}"
            );
        }
    }
    assert!(!html.contains("container-reveal-diagnostics"));
}

#[test]
fn diagnostic_tree_contains_live_options_nested_scopes_and_large_flat_list() {
    fn app() -> Element {
        rsx! { UseContainerRevealExamples { has_diagnostics: true } }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("id=\"reveal-inner\"") && html.contains("id=\"reveal-outer\""));
    assert_eq!(html.matches("Actions ").count(), 500);
    assert!(html.contains("Outside-container fallback"));
    assert!(html.contains("id=\"reveal-live-content\""));
}
