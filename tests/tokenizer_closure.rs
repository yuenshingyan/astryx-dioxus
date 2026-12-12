use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    BaseTypeaheadOption, ElementSize, FieldStatusInput, Icon, InputGroup, InputStatusType,
    SelectorPresentation, TokenizerOverflowBehavior, TokenizerStatusVariant,
    TokenizerTokenRenderProps, TokenizerWithOptions,
};

#[component]
fn LeadingArtwork() -> Element {
    rsx! { svg { "data-component-artwork": "true", path { d: "M0 0h8v8" } } }
}

#[test]
fn token_render_slots_placeholder_and_field_content_preserve_public_contracts() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            for (name, icon) in [
                ("name", rsx! { Icon { icon: "search" } }),
                ("component", rsx! { LeadingArtwork {} }),
                ("node", rsx! { em { "Arbitrary leading node" } }),
            ] {
                section { id: "slot-{name}",
                    TokenizerWithOptions { id: "slot-control-{name}", label: "Slot tags", value: items(),
                        on_change: |_| {}, start_icon: icon, placeholder: "Search tags",
                        description: "Selection help", label_tooltip: "Category help",
                        status: FieldStatusInput { status_type: InputStatusType::Error,
                            message: Some("Selection invalid".into()), message_id: None },
                        end_content: rsx! { button { "Apply" } output { "2 selected" } },
                    }
                }
            }
            section { id: "slot-empty",
                TokenizerWithOptions { label: "Empty", value: vec![], placeholder: "Search tags", on_change: |_| {} }
            }
            section { id: "slot-custom",
                TokenizerWithOptions { label: "Custom", value: items(), on_change: |_| {},
                    render_token: move |props: TokenizerTokenRenderProps| rsx! {
                        span { "data-custom-id": props.item.id,
                            "data-can-remove": props.on_remove.is_some().to_string(), "Custom {props.item.label}" }
                    },
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for name in ["name", "component", "node"] {
        let section = html
            .split(&format!("id=\"slot-{name}\""))
            .nth(1)
            .unwrap()
            .split("</section>")
            .next()
            .unwrap();
        let input = opening_tag(section, "role=\"combobox\"");
        assert!(!input.contains("placeholder="));
        assert!(input.contains(&format!(
            "aria-describedby=\"slot-control-{name}-desc slot-control-{name}-status\""
        )));
        assert!(input.contains("aria-invalid=\"true\""));
        assert!(section.contains(&format!("for=\"slot-control-{name}\"")));
        assert!(section.contains("Selection help"));
        assert!(section.contains("Selection invalid"));
        assert!(section.contains("aria-label=\"About Slot tags\""));
        assert!(section.contains("Category help"));
        assert!(section.contains("astryx-tokenizer__start"));
        assert!(section.contains("astryx-tokenizer__end"));
        assert!(section.contains("<button"));
        assert!(section.contains("2 selected"));
        assert!(section.contains("aria-label=\"Remove Label engineering\""));
        assert!(section.contains("aria-label=\"Remove Label design\""));
        assert!(section.contains(match name {
            "name" => "<svg",
            "component" => "data-component-artwork=\"true\"",
            _ => "Arbitrary leading node",
        }));
    }
    let empty = html.split("id=\"slot-empty\"").nth(1).unwrap();
    assert!(opening_tag(empty, "role=\"combobox\"").contains("placeholder=\"Search tags\""));
    let custom = html.split("id=\"slot-custom\"").nth(1).unwrap();
    assert_eq!(custom.matches("data-can-remove=\"true\"").count(), 2);
    assert!(custom.contains("data-custom-id=\"engineering\""));
    assert!(custom.contains("Custom Label engineering"));
    assert!(!custom.contains("astryx-token__label"));
}

#[test]
fn clear_is_inline_only_while_search_hint_and_action_remain_outside_sheet_trigger() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            for (name, presentation) in [
                ("inline", SelectorPresentation::Popover),
                ("sheet", SelectorPresentation::BottomSheet),
            ] {
                section { id: "named-pattern-{name}",
                    TokenizerWithOptions { id: "pattern-control-{name}", label: "Team Members",
                        presentation, value: items(), html_name: "members", has_clear: true,
                        on_change: |_| {},
                        start_icon: rsx! { svg { "aria-hidden": "true", "data-search-hint": "true" } },
                        end_content: rsx! { button { r#type: "button", "Apply" } },
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for name in ["inline", "sheet"] {
        let section = html
            .split(&format!("id=\"named-pattern-{name}\""))
            .nth(1)
            .unwrap()
            .split("</section>")
            .next()
            .unwrap();
        assert_eq!(
            section.contains("aria-label=\"Clear all\""),
            name == "inline"
        );
        assert!(section.contains(&format!("for=\"pattern-control-{name}\"")));
        assert!(opening_tag(section, "data-search-hint=").contains("aria-hidden=\"true\""));
        let end = section.split("astryx-tokenizer__end\"").nth(1).unwrap();
        assert!(opening_tag(end, "type=\"button\"").starts_with("button "));
        assert!(end.contains("Apply"));
        assert_eq!(section.matches("name=\"members\"").count(), 2);
        if name == "sheet" {
            let trigger = section
                .split("class=\"astryx-tokenizer__trigger\"")
                .nth(1)
                .unwrap()
                .split("</button>")
                .next()
                .unwrap();
            assert!(!trigger.contains("Apply"));
            assert!(!trigger.contains("data-search-hint="));
            assert!(trigger.contains("aria-haspopup=\"dialog\""));
        }
    }
}

#[test]
fn disabled_layer_without_reason_is_native_disabled_but_reason_preserves_focusability() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            for (name, overflow, message) in [
                ("ordinary", TokenizerOverflowBehavior::None, None),
                ("layer", TokenizerOverflowBehavior::UnfocusedLayer, None),
                ("blank", TokenizerOverflowBehavior::UnfocusedLayer, Some("  ".to_string())),
                ("reason", TokenizerOverflowBehavior::UnfocusedLayer, Some("Permission required".to_string())),
            ] {
                section { id: "disabled-{name}",
                    TokenizerWithOptions { id: "disabled-control-{name}", label: "Disabled", value: items(),
                        is_disabled: true, disabled_message: message, token_overflow_behavior: overflow,
                        on_change: |_| {},
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for name in ["ordinary", "layer", "blank", "reason"] {
        let section = html
            .split(&format!("id=\"disabled-{name}\""))
            .nth(1)
            .unwrap()
            .split("</section>")
            .next()
            .unwrap();
        let input = opening_tag(section, "role=\"combobox\"");
        assert!(input.contains("aria-disabled=\"true\""));
        assert!(input.contains("readonly"));
        // Check the native boolean attribute, not the aria-disabled substring.
        assert_eq!(
            input
                .split_whitespace()
                .any(|attr| attr == "disabled" || attr.starts_with("disabled=")),
            matches!(name, "layer" | "blank")
        );
        assert!(!input.contains("tabindex=\"-1\""));
        assert_eq!(input.contains("aria-describedby="), name == "reason");
        assert_eq!(section.contains("Permission required"), name == "reason");
        assert!(!section.contains("aria-label=\"Remove "));
    }
}

#[test]
fn boolean_defaults_and_enabled_flags_preserve_label_and_disabled_contracts() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            section { id: "flags-default",
                TokenizerWithOptions { label: "Default flags", value: items(), on_change: |_| {} }
            }
            section { id: "flags-enabled",
                TokenizerWithOptions { label: "Enabled flags", value: items(), on_change: |_| {},
                    has_clear: true, has_entries_on_focus: true, has_auto_focus: true,
                    has_create: true, is_label_hidden: true, is_required: true,
                }
            }
            section { id: "flags-optional",
                TokenizerWithOptions { label: "Optional", value: items(), on_change: |_| {}, is_optional: true }
            }
            section { id: "flags-disabled",
                TokenizerWithOptions { label: "Disabled", value: items(), on_change: |_| {},
                    html_name: "tags", has_clear: true, is_disabled: true,
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let section = |id| {
        html.split(&format!("id=\"{id}\""))
            .nth(1)
            .unwrap()
            .split("</section>")
            .next()
            .unwrap()
    };
    let default = section("flags-default");
    assert!(!default.contains("aria-label=\"Clear all\""));
    assert!(!default.contains("data-label-hidden=\"true\""));
    assert!(!default.contains("aria-required="));
    assert!(!default.contains("aria-disabled="));
    assert!(!default.contains("astryx-field-label__marker"));
    let enabled = section("flags-enabled");
    assert!(enabled.contains("aria-label=\"Clear all\""));
    assert!(enabled.contains("data-label-hidden=\"true\""));
    assert!(opening_tag(enabled, "role=\"combobox\"").contains("aria-required=\"true\""));
    assert!(enabled.contains("Enabled flags"));
    let optional = section("flags-optional");
    assert!(optional.contains("Optional"));
    assert!(optional.contains("astryx-field-label__marker"));
    assert!(!optional.contains("aria-required="));
    let disabled = section("flags-disabled");
    let input = opening_tag(disabled, "role=\"combobox\"");
    assert!(input.contains("aria-disabled=\"true\""));
    assert!(input.contains("readonly"));
    assert!(!disabled.contains("aria-label=\"Clear all\""));
    assert!(!disabled.contains("aria-label=\"Remove "));
    assert!(!disabled.contains("name=\"tags\""));
}

#[test]
fn selection_cap_hides_input_only_at_or_above_limit() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            for cap in [1_usize, 2, 3] {
                section { id: "cap-{cap}",
                    TokenizerWithOptions { label: "Capped", value: items(), max_entries: cap,
                        html_name: "chosen", on_change: |_| {},
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for cap in [1, 2, 3] {
        let section = html
            .split(&format!("id=\"cap-{cap}\""))
            .nth(1)
            .unwrap()
            .split("</section>")
            .next()
            .unwrap();
        assert_eq!(section.contains("role=\"combobox\""), cap > 2);
        assert_eq!(section.matches("name=\"chosen\"").count(), 2);
        assert_eq!(section.matches("astryx-tokenizer__token\"").count(), 2);
    }
}

fn items() -> Vec<BaseTypeaheadOption> {
    ["engineering", "design"]
        .into_iter()
        .map(|id| BaseTypeaheadOption {
            id: id.into(),
            label: format!("Label {id}"),
            description: None,
        })
        .collect()
}

fn opening_tag<'a>(html: &'a str, marker: &str) -> &'a str {
    html.split('<')
        .find(|tag| {
            tag.split('>')
                .next()
                .is_some_and(|tag| tag.contains(marker))
        })
        .and_then(|tag| tag.split('>').next())
        .unwrap_or_else(|| panic!("missing {marker}: {html}"))
}

#[test]
fn sizes_default_to_medium_and_input_group_overrides_every_explicit_size() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            TokenizerWithOptions { label: "Default", value: vec![], on_change: |_| {} }
            for size in [ElementSize::Small, ElementSize::Medium, ElementSize::Large] {
                section { id: "standalone-{size.as_str()}",
                    TokenizerWithOptions { label: "Standalone", size, value: vec![], on_change: |_| {} }
                }
                for child_size in [ElementSize::Small, ElementSize::Medium, ElementSize::Large] {
                    section { id: "group-{size.as_str()}-{child_size.as_str()}",
                        InputGroup { label: "Group", size,
                            TokenizerWithOptions { label: "Grouped", size: child_size, value: vec![], on_change: |_| {} }
                        }
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let root = "class=\"astryx-tokenizer astryx-tokenizer--configured\"";
    assert!(opening_tag(&html, root).contains("data-size=\"md\""));
    assert!(!opening_tag(&html, root).contains("data-overflow="));
    for size in ["sm", "md", "lg"] {
        let standalone = html
            .split(&format!("id=\"standalone-{size}\""))
            .nth(1)
            .unwrap();
        assert!(opening_tag(standalone, root).contains(&format!("data-size=\"{size}\"")));
        for child in ["sm", "md", "lg"] {
            let grouped = html
                .split(&format!("id=\"group-{size}-{child}\""))
                .nth(1)
                .unwrap();
            assert!(opening_tag(grouped, root).contains(&format!("data-size=\"{size}\"")));
        }
    }
}

#[test]
fn status_matrix_wires_severity_message_placement_and_info_tip_control() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            for (severity_name, severity) in [
                ("warning", InputStatusType::Warning),
                ("error", InputStatusType::Error),
                ("success", InputStatusType::Success),
            ] {
                for (name, variant) in [
                    ("attached", TokenizerStatusVariant::Attached),
                    ("detached", TokenizerStatusVariant::Detached),
                    ("tooltip", TokenizerStatusVariant::Tooltip),
                ] {
                    section { id: "{severity_name}-{name}",
                        TokenizerWithOptions {
                            id: "control-{severity_name}-{name}", label: "Status", value: vec![],
                            status: FieldStatusInput { status_type: severity, message: Some("Review selection".into()), message_id: None },
                            status_variant: variant, on_change: |_| {},
                        }
                    }
                }
            }
            section { id: "default-status",
                TokenizerWithOptions { label: "Default status", value: vec![], on_change: |_| {},
                    status: FieldStatusInput { status_type: InputStatusType::Warning, message: Some("Default attached".into()), message_id: None },
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for severity in ["warning", "error", "success"] {
        for variant in ["attached", "detached", "tooltip"] {
            let section = html
                .split(&format!("id=\"{severity}-{variant}\""))
                .nth(1)
                .unwrap()
                .split("</section>")
                .next()
                .unwrap();
            assert!(
                section.contains(&format!("data-status=\"{severity}\"")),
                "{section}"
            );
            let input = opening_tag(section, "role=\"combobox\"");
            assert_eq!(input.contains("aria-invalid=\"true\""), severity == "error");
            assert!(input.contains(&format!(
                "aria-describedby=\"control-{severity}-{variant}-status\""
            )));
            assert!(section.contains("Review selection"));
            if variant == "tooltip" {
                assert!(opening_tag(section, "class=\"astryx-info-tip ").starts_with("button "));
                assert!(section.contains("aria-label=\"Validation message\""));
                assert!(!section.contains("astryx-field-status"));
            } else {
                assert!(
                    section.contains(&format!("data-variant=\"{variant}\"")),
                    "{section}"
                );
                assert!(
                    opening_tag(section, "class=\"astryx-field-status ")
                        .contains(&format!("data-type=\"{severity}\""))
                );
                assert!(!section.contains("astryx-info-tip"));
            }
        }
    }
    let default_status = html.split("id=\"default-status\"").nth(1).unwrap();
    assert!(default_status.contains("data-variant=\"attached\""));
}

#[test]
fn presentation_and_overflow_matrix_keeps_collapse_inline_only() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            for (name, presentation) in [
                ("popover", SelectorPresentation::Popover),
                ("sheet", SelectorPresentation::BottomSheet),
                ("adaptive", SelectorPresentation::Adaptive),
            ] {
                for (mode, behavior) in [
                    ("none", TokenizerOverflowBehavior::None),
                    ("inline", TokenizerOverflowBehavior::UnfocusedInline),
                    ("layer", TokenizerOverflowBehavior::UnfocusedLayer),
                ] {
                    section { id: "{name}-{mode}",
                        TokenizerWithOptions { label: "Overflow", presentation, token_overflow_behavior: behavior,
                            value: items(), html_name: "tags", on_change: |_| {},
                        }
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for presentation in ["popover", "sheet", "adaptive"] {
        for mode in ["none", "inline", "layer"] {
            let section = html
                .split(&format!("id=\"{presentation}-{mode}\""))
                .nth(1)
                .unwrap()
                .split("</section>")
                .next()
                .unwrap();
            let root = opening_tag(
                section,
                "class=\"astryx-tokenizer astryx-tokenizer--configured\"",
            );
            let is_sheet = presentation == "sheet";
            assert!(root.contains(if is_sheet {
                "data-presentation=\"bottom-sheet\""
            } else {
                "data-presentation=\"popover\""
            }));
            assert_eq!(section.contains("role=\"combobox\""), !is_sheet);
            if is_sheet || mode == "none" {
                assert!(!root.contains("data-overflow="));
                assert!(!section.contains("astryx-tokenizer__overflow"));
            } else {
                assert!(root.contains(&format!("data-overflow=\"{mode}\"")));
                assert!(section.contains("astryx-tokenizer__overflow"));
            }
            let hidden: Vec<_> = section
                .split('<')
                .filter(|tag| tag.starts_with("input ") && tag.contains("type=\"hidden\""))
                .collect();
            assert_eq!(hidden.len(), 2);
            assert!(hidden.iter().all(|tag| tag.contains("name=\"tags\"")));
            assert!(hidden[0].contains("value=\"engineering\""));
            assert!(hidden[1].contains("value=\"design\""));
        }
    }
}
