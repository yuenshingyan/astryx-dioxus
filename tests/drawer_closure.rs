use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{DialogPurpose, Drawer};

#[test]
fn omitted_options_lower_to_end_modal_info_without_a_builtin_exit() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Drawer { is_open: true, on_open_change: |_| {}, label: "Host details",
                "Caller content"
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let root = html.split_once('>').expect("native host").0;
    assert!(root.starts_with("<dialog "), "{html}");
    for attribute in [
        "data-side=\"end\"",
        "data-has-scrim=\"true\"",
        "data-purpose=\"info\"",
        "data-open=\"true\"",
        "aria-label=\"Host details\"",
    ] {
        assert!(root.contains(attribute), "missing {attribute}: {html}");
    }
    assert!(
        !root.contains(" open"),
        "SSR must not claim native presence: {html}"
    );
    assert!(!root.contains("aria-modal"), "{html}");
    assert!(!root.contains("role="), "{html}");
    assert!(
        !html.contains("<button"),
        "Drawer must not invent an exit: {html}"
    );
    assert!(html.contains("Caller content"), "{html}");
}

#[test]
fn purpose_and_scrim_matrix_only_marks_required_modal_as_alertdialog() {
    for has_scrim in [true, false] {
        for (purpose, name) in [
            (DialogPurpose::Info, "info"),
            (DialogPurpose::Form, "form"),
            (DialogPurpose::Required, "required"),
        ] {
            let mut dom = VirtualDom::new_with_props(
                |(has_scrim, purpose): (bool, DialogPurpose)| {
                    rsx! {
                        Drawer { is_open: false, on_open_change: |_| {},
                            label: "Caller named panel", has_scrim, purpose,
                            button { "Caller exit" }
                        }
                    }
                },
                (has_scrim, purpose),
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            let root = html.split_once('>').expect("native host").0;
            assert!(root.contains(&format!("data-purpose=\"{name}\"")), "{html}");
            assert!(
                root.contains(&format!("data-has-scrim=\"{has_scrim}\"")),
                "{html}"
            );
            assert!(root.contains("data-open=\"false\""), "{html}");
            assert_eq!(
                root.contains("role=\"alertdialog\""),
                has_scrim && purpose == DialogPurpose::Required,
                "{html}"
            );
            assert!(!root.contains(" open"), "{html}");
            assert!(!root.contains("aria-modal"), "{html}");
            assert_eq!(html.matches("<button").count(), 1, "{html}");
            assert!(html.contains("Caller exit</button>"), "{html}");
        }
    }
}
