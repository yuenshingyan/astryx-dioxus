use astryx_dioxus::{
    Button, Collapsible, CollapsibleGroup, CollapsibleGroupDensity, CollapsibleGroupValue,
    LayerContentBoundary, RadioList, RadioListItem,
};
use dioxus::prelude::*;

/// Scope-only integration; no modal/portal or complete AX rehosting is claimed.
#[component]
pub fn LayerMembershipContextExamples() -> Element {
    let mut group_value = use_signal(|| CollapsibleGroupValue::Single(Some("layer".into())));
    let mut group_events = use_signal(|| 0);
    let mut local_group_events = use_signal(|| 0);
    let mut standalone_events = use_signal(|| 0);
    let mut has_layers = use_signal(|| true);
    let mut density = use_signal(|| CollapsibleGroupDensity::Compact);
    let mut is_outer_disabled = use_signal(|| true);
    let mut outer_radio = use_signal(|| "outer-a".to_string());
    let mut inner_radio = use_signal(|| "inner-a".to_string());
    let mut outer_events = use_signal(|| 0);
    let mut inner_events = use_signal(|| 0);
    rsx! {
        section { id: "layer-membership-context-examples",
            h2 { "Layer scopes — shared coordination, local membership" }
            p { "This context-only fixture does not portal or rehost its DOM." }
            Button { id: "membership-toggle-layers", label: "Mount or unmount layer scopes", onclick: move |_| has_layers.toggle() }
            Button { id: "membership-multiple", label: "Use multiple disclosure selection", onclick: move |_| group_value.set(CollapsibleGroupValue::Multiple(vec!["outer".into(), "layer".into()])) }
            Button { id: "membership-density", label: "Change outer disclosure density", onclick: move |_| density.set(CollapsibleGroupDensity::Spacious) }
            Button { id: "membership-radio-enabled", label: "Toggle outer radio availability", onclick: move |_| is_outer_disabled.toggle() }
            CollapsibleGroup { has_dividers: true, density: density(), value: group_value(),
                on_change: move |next| { group_value.set(next); group_events += 1; },
                Collapsible { id: "membership-outer-disclosure", value: "outer", trigger: rsx! { "Outer coordinated item" }, "Outer content" }
                if has_layers() { LayerContentBoundary {
                    section { id: "membership-disclosure-layer",
                        input { id: "membership-draft", aria_label: "Retained scope draft" }
                        Collapsible { id: "membership-layer-disclosure", value: "layer", on_open_change: move |_| standalone_events += 1, trigger: rsx! { "Layer coordinated item" }, "Shared value without outer chrome" }
                        CollapsibleGroup { has_dividers: true, density: CollapsibleGroupDensity::Balanced,
                            default_value: CollapsibleGroupValue::Single(Some("local".into())),
                            on_change: move |_| local_group_events += 1,
                            Collapsible { id: "membership-inner-disclosure", value: "local", trigger: rsx! { "Inner-owned item" }, "Inner content" }
                            LayerContentBoundary {
                                Collapsible { id: "membership-deep-disclosure", value: "local", trigger: rsx! { "Nested inner-coordinated item" }, "Inner value without inner chrome" }
                            }
                        }
                    }
                } }
                Collapsible { id: "membership-sibling-disclosure", value: "outer", trigger: rsx! { "Outer sibling" }, "Sibling content" }
            }
            p { id: "membership-group-events", "Outer changes: {group_events}; inner changes: {local_group_events}" }
            p { id: "membership-standalone-events", "Standalone changes: {standalone_events}" }
            RadioList { label: "Outer radio owner", html_name: "membership-outer-radio", value: outer_radio(),
                is_disabled: is_outer_disabled(), disabled_message: "Outer disabled reason",
                on_change: move |next| { outer_radio.set(next); outer_events += 1; },
                RadioListItem { label: "Outer A", value: "outer-a" }
                if has_layers() { LayerContentBoundary {
                    section { id: "membership-radio-layer",
                        ErrorBoundary { handle_error: |_| rsx! { output { id: "membership-missing-radio-owner", "A layer radio requires a content-local RadioList" } },
                            RadioListItem { label: "Detached radio must not render", value: "detached" }
                        }
                        RadioList { label: "Inner radio owner", html_name: "membership-inner-radio", value: inner_radio(),
                            on_change: move |next| { inner_radio.set(next); inner_events += 1; },
                            RadioListItem { label: "Inner A", value: "inner-a" }
                            RadioListItem { label: "Inner B", value: "inner-b" }
                            LayerContentBoundary {
                                ErrorBoundary { handle_error: |_| rsx! { output { id: "membership-deep-missing-owner", "Nested layer requires another local owner" } },
                                    RadioListItem { label: "Nested detached radio must not render", value: "deep-detached" }
                                }
                                RadioList { label: "Nested radio owner", html_name: "membership-deep-radio", value: "deep-a",
                                    RadioListItem { label: "Nested A", value: "deep-a" }
                                }
                            }
                        }
                    }
                } }
                RadioListItem { label: "Outer B", value: "outer-b" }
            }
            p { id: "membership-radio-events", "Outer changes: {outer_events}; inner changes: {inner_events}" }
        }
    }
}
