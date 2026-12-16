use astryx_dioxus::{
    Button, LayerContentBoundary, Layout, LayoutFooter, LayoutHeader, LayoutHeight, MetadataList,
    MetadataListItem, MetadataListLabelConfig, MetadataListLabelPosition, MetadataListOrientation,
};
use dioxus::prelude::*;

/// Exercises context isolation only, not a Layer renderer or popup host.
#[component]
pub fn LayerDefaultContextExamples() -> Element {
    let mut outer_divider = use_signal(|| Some(true));
    let mut inner_divider = use_signal(|| Some(true));
    let mut inner_label = use_signal(|| Some(MetadataListLabelPosition::Top));
    rsx! {
        section { id: "layer-default-context-examples",
            h2 { "Layer defaults — absent owners and explicit overrides" }
            Button { id: "default-context-outer-off", label: "Disable outer dividers", onclick: move |_| outer_divider.set(Some(false)) }
            Button { id: "default-context-outer-none", label: "Omit outer divider default", onclick: move |_| outer_divider.set(None) }
            Button { id: "default-context-outer-on", label: "Enable outer dividers", onclick: move |_| outer_divider.set(Some(true)) }
            Button { id: "default-context-inner-off", label: "Disable inner defaults", onclick: move |_| {
                inner_divider.set(Some(false)); inner_label.set(Some(MetadataListLabelPosition::Start));
            } }
            Button { id: "default-context-inner-none", label: "Omit inner defaults", onclick: move |_| {
                inner_divider.set(None); inner_label.set(None);
            } }
            Button { id: "default-context-inner-on", label: "Enable inner defaults", onclick: move |_| {
                inner_divider.set(Some(true)); inner_label.set(Some(MetadataListLabelPosition::Top));
            } }
            Layout { height: LayoutHeight::Auto, default_has_dividers: outer_divider(),
                header: rsx! { LayoutHeader { id: "default-context-outer-header", "Outer header" } },
                MetadataList { orientation: MetadataListOrientation::Horizontal,
                    MetadataListItem { label: "Outer metadata", test_id: "default-context-outer-item",
                        LayerContentBoundary {
                            section { id: "default-context-boundary",
                                input { id: "default-context-input", aria_label: "Retained default-context draft" }
                                LayoutHeader { id: "default-context-clear-header", "Layer header" }
                                LayoutFooter { id: "default-context-clear-footer", "Layer footer" }
                                dl { id: "default-context-clear-list",
                                    MetadataListItem { label: "Layer metadata", test_id: "default-context-clear-item", "Inline fallback" }
                                }
                                Layout { height: LayoutHeight::Auto, default_has_dividers: inner_divider(),
                                    header: rsx! { LayoutHeader { id: "default-context-inner-header", "Inner header" } },
                                    footer: rsx! { LayoutFooter { id: "default-context-inner-footer", "Inner footer" } },
                                    Layout { height: LayoutHeight::Auto,
                                        header: rsx! { LayoutHeader { id: "default-context-grandchild-header", "Inherited inner header" } },
                                    }
                                    MetadataList { label: MetadataListLabelConfig { position: inner_label(), width: None },
                                        MetadataListItem { label: "Inner metadata", test_id: "default-context-inner-item",
                                            "Inner-owned presentation"
                                            LayerContentBoundary {
                                                LayoutHeader { id: "default-context-deep-header", "Nested layer header" }
                                                dl { MetadataListItem { label: "Nested metadata", test_id: "default-context-deep-item", "Nested inline fallback" } }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        LayoutFooter { id: "default-context-sibling-footer", "Outer sibling footer" }
                    }
                }
            }
        }
    }
}
