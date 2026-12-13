use dioxus::dioxus_core::consume_context_from_scope;
use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{List, ListDensity, ListEdge, ListItem, ListMarkerStyle};

#[component]
fn StaticKeyedUpdates() -> Element {
    let phase = use_context_provider(|| Signal::new(0_u8));
    let labels = match phase() {
        0 => vec!["Alpha", "Beta"],
        1 => vec!["Beta", "Gamma", "Alpha"],
        _ => vec!["Gamma"],
    };
    rsx! {
        List {
            for label in labels {
                ListItem { key: "{label}", label }
            }
        }
    }
}

#[test]
fn reconciliation_keys_without_a_layout_handle_do_not_hold_insert_remove_or_reorder() {
    let mut dom = VirtualDom::new(StaticKeyedUpdates);
    dom.rebuild_in_place();
    let mut phase = dom
        .in_runtime(|| consume_context_from_scope::<Signal<u8>>(ScopeId::APP).expect("test phase"));
    for (next_phase, labels) in [
        (0, vec!["Alpha", "Beta"]),
        (1, vec!["Beta", "Gamma", "Alpha"]),
        (2, vec!["Gamma"]),
    ] {
        if next_phase != 0 {
            dom.in_runtime(|| phase.set(next_phase));
            dom.render_immediate_to_vec();
        }
        let html = render(&dom);
        let rows = html.split("<li ").skip(1).collect::<Vec<_>>();
        assert_eq!(rows.len(), labels.len(), "{html}");
        for (row, label) in rows.iter().zip(labels) {
            assert!(row.contains(&format!(">{label}</span>")), "{html}");
        }
        // Reconciliation keys alone must not opt static rows into reorder UI.
        for absent in [
            "<button",
            "aria-pressed",
            "data-astryx-reordering",
            "data-item-key",
            "animation:",
            "transform:",
            "inert",
            "aria-hidden",
        ] {
            assert!(!html.contains(absent), "unexpected {absent}: {html}");
        }
    }
}

#[test]
fn only_bleed_publishes_corner_handoff_on_the_container_child() {
    for edge in [
        ListEdge::Padded,
        ListEdge::Flush,
        ListEdge::Outset,
        ListEdge::Bleed,
    ] {
        for has_header in [false, true] {
            let header = has_header.then(|| rsx! { "Header" });
            let html = render_element(rsx! {
                List { edge, header,
                    ListItem { label: "First" }
                    ListItem { label: "Last" }
                }
            });
            assert_eq!(
                html.matches("data-container-corner=").count(),
                usize::from(edge == ListEdge::Bleed),
                "{html}"
            );
            if edge == ListEdge::Bleed {
                let root = html.split('>').next().unwrap();
                assert!(root.contains("data-container-corner="), "{html}");
                assert_eq!(html.starts_with("<div "), has_header, "{html}");
            }
        }
    }
}

#[test]
fn list_settings_reach_every_row_in_all_density_divider_marker_edge_combinations() {
    for (density, density_name) in [
        (ListDensity::Compact, "compact"),
        (ListDensity::Balanced, "balanced"),
        (ListDensity::Spacious, "spacious"),
    ] {
        for has_dividers in [false, true] {
            for (list_style, marker_name) in [
                (ListMarkerStyle::None, "none"),
                (ListMarkerStyle::Disc, "disc"),
                (ListMarkerStyle::Decimal, "decimal"),
                (ListMarkerStyle::Circle, "circle"),
            ] {
                for (edge, edge_name) in [
                    (ListEdge::Padded, "padded"),
                    (ListEdge::Flush, "flush"),
                    (ListEdge::Outset, "outset"),
                    (ListEdge::Bleed, "bleed"),
                ] {
                    let html = render_element(rsx! {
                        List { density, has_dividers, list_style, edge,
                            ListItem { label: "First" }
                            ListItem { label: "Second" }
                        }
                    });
                    let tag = if list_style == ListMarkerStyle::Decimal {
                        "ol"
                    } else {
                        "ul"
                    };
                    assert!(html.starts_with(&format!("<{tag} ")), "{html}");
                    assert!(html.contains("role=\"list\""), "{html}");
                    assert!(html.contains(&format!("data-edge=\"{edge_name}\"")));
                    assert!(html.contains(&format!("data-list-style=\"{marker_name}\"")));
                    assert_eq!(
                        html.matches(&format!("data-density=\"{density_name}\""))
                            .count(),
                        3
                    );
                    assert_eq!(html.matches("<li ").count(), 2);
                    assert_eq!(html.contains("data-dividers=\"true\""), has_dividers);
                    assert_eq!(
                        html.matches("astryx-list-item--divided").count(),
                        if has_dividers { 2 } else { 0 }
                    );
                    if edge != ListEdge::Padded {
                        assert_eq!(
                            html.matches(&format!("astryx-list-item--{edge_name}"))
                                .count(),
                            2
                        );
                    }
                    if list_style == ListMarkerStyle::None {
                        assert!(!html.contains("astryx-list-item__marker"));
                    } else {
                        assert_eq!(
                            html.matches(&format!("data-kind=\"{marker_name}\""))
                                .count(),
                            2
                        );
                        assert_eq!(html.matches("aria-hidden=\"true\"").count(), 2);
                        assert!(html.contains("counter-reset:astryx-list 0"));
                    }
                    assert!(
                        !html.contains(" start="),
                        "default start is native 1: {html}"
                    );
                    assert!(!html.contains("tabindex="));
                }
            }
        }
    }
}

#[test]
fn list_headers_have_distinct_ids_and_override_only_their_own_list_name() {
    let html = render_element(rsx! {
        div {
            List { header: rsx! { "First heading" }, "aria-labelledby": "ignored",
                ListItem { label: "First" }
            }
            List { header: rsx! { "Second heading" }, list_style: ListMarkerStyle::Decimal,
                ListItem { label: "Second" }
            }
            List { "aria-labelledby": "caller-heading", ListItem { label: "Third" } }
            List { ListItem { label: "Unnamed" } }
        }
    });
    let names: Vec<_> = html
        .split("aria-labelledby=\"")
        .skip(1)
        .map(|part| part.split('"').next().unwrap())
        .collect();
    assert_eq!(names.len(), 3, "{html}");
    assert_ne!(names[0], names[1]);
    assert_eq!(names[2], "caller-heading");
    assert!(html.contains(&format!("id=\"{}\">First heading</div>", names[0])));
    assert!(html.contains(&format!("id=\"{}\">Second heading</div>", names[1])));
    assert!(!html.contains("ignored"));
    assert_eq!(html.matches("astryx-list__header").count(), 2);
}

#[test]
fn ordered_starts_accept_signed_boundaries_without_limiting_row_count() {
    for start in [i32::MIN, -1, 0, 1, 98, i32::MAX] {
        let html = render_element(rsx! {
            List { list_style: ListMarkerStyle::Decimal, start,
                for index in 0..137 {
                    ListItem { key: "{index}", label: format!("Row {index}") }
                }
            }
        });
        assert!(html.starts_with("<ol "));
        assert_eq!(html.matches("<li ").count(), 137);
        assert_eq!(html.matches("data-kind=\"decimal\"").count(), 137);
        assert!(html.contains(&format!(
            "counter-reset:astryx-list {}",
            i64::from(start) - 1
        )));
        if start == 1 {
            assert!(!html.contains(" start="));
        } else {
            assert!(html.contains(&format!(" start={start}")), "{html}");
        }
        assert!(html.contains("Row 136"));
    }
}
