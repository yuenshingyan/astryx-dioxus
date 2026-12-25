use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Dialog, DialogHeader, DialogPurpose, Drawer, MobileNav};

#[test]
fn server_preserves_open_requests_without_creating_native_top_layers() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Dialog { is_open: true, on_open_change: |_| {}, purpose: DialogPurpose::Required,
                DialogHeader { title: rsx! { "Confirm operation" }, title_id: "confirmation" }
            }
            Drawer { is_open: true, on_open_change: |_| {}, has_scrim: false, label: "Inspector",
                input { "data-autofocus": "", "aria-label": "Find property" }
            }
            MobileNav { is_open: true, id: "sections", header_text: "Sections",
                a { href: "#overview", "Overview" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let roots: Vec<_> = html
        .match_indices("<dialog ")
        .map(|(start, _)| html[start..].split('>').next().unwrap())
        .collect();
    assert_eq!(roots.len(), 3, "{html}");
    for root in &roots {
        assert!(root.contains(" data-open=\"true\""), "{root}");
        for native in [
            " open",
            " popover",
            " aria-modal",
            " data-dialog-entering",
            " data-drawer-order",
            " data-entering",
        ] {
            assert!(!root.contains(native), "{root}");
        }
    }
    assert!(roots[0].contains("role=\"alertdialog\""), "{html}");
    assert!(
        roots[0].contains("data-dialog-name-mode=\"automatic\""),
        "{html}"
    );
    assert!(!roots[0].contains("aria-labelledby="), "{html}");
    assert!(html.contains("id=\"confirmation\""), "{html}");
    assert!(roots[1].contains("data-has-scrim=\"false\""), "{html}");
    assert!(html.contains("data-autofocus=\"\""), "{html}");
    assert!(roots[2].contains("id=\"sections\""), "{html}");
    assert!(
        html.contains("<nav class=\"astryx-mobile-nav__content\" aria-label=\"Sections\""),
        "{html}"
    );
}

#[test]
fn inline_dialog_never_emits_the_modal_owner_or_title_autofocus() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Dialog { is_open: true, is_inline: true, on_open_change: |_| {},
                label: "Inline settings",
                DialogHeader { title: rsx! { "Settings" } }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.starts_with("<div "), "{html}");
    assert!(html.contains("aria-label=\"Inline settings\""), "{html}");
    assert!(!html.contains("<dialog"), "{html}");
    assert!(!html.contains("data-astryx-dialog-owner"), "{html}");
    assert!(!html.contains("data-autofocus"), "{html}");
}
