use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuRadioGroup, DropdownMenuRadioItem, DropdownMenuSubMenu,
};

#[test]
fn title_owns_the_group_name_and_keeps_row_order() {
    let html = render_element(rsx! { DropdownMenuGroup {
        id: "history", role: "presentation", "aria-labelledby": "caller", title: rsx! { span { "Version history" } },
        class: "version-actions", style: "color:inherit", "data-tracking": "version-history", "aria-describedby": "history-hint",
        DropdownMenuItem { label: "Restore" }
    } });
    let (_, labelled_by) = html.split_once("aria-labelledby=\"").unwrap();
    let heading_id = labelled_by.split('"').next().unwrap();
    assert!(html.starts_with("<div role=\"group\""), "{html}");
    assert!(
        html.contains("id=\"history\"")
            && !html.contains("caller")
            && !html.contains("presentation")
    );
    assert!(html.contains(&format!(
        "id=\"{heading_id}\" class=\"astryx-dropdown-menu-section-heading\""
    )));
    let (root, _) = html.split_once('>').unwrap();
    for attribute in [
        "class=\"version-actions\"",
        "style=\"color:inherit\"",
        "data-tracking=\"version-history\"",
        "aria-describedby=\"history-hint\"",
    ] {
        assert!(root.contains(attribute), "{root}");
    }
    assert!(html.find("Version history").unwrap() < html.find("Restore").unwrap());
}

#[test]
fn empty_title_does_not_override_the_caller_name() {
    let html = render_element(
        rsx! { DropdownMenuGroup { title: rsx! { if false { "Empty" } }, "aria-labelledby": "caller" } },
    );
    assert!(html.contains("role=\"group\"") && html.contains("aria-labelledby=\"caller\""));
    assert!(!html.contains("astryx-dropdown-menu-section-heading"));
    let unnamed = render_element(rsx! { DropdownMenuGroup {} });
    assert_eq!(unnamed, "<div role=\"group\"></div>");
}

#[test]
fn titled_group_can_contain_all_compound_row_types() {
    // Build the row callbacks inside the Dioxus runtime owned by the DOM.
    let mut dom = VirtualDom::new(|| {
        rsx! {
            DropdownMenu { label: "Actions",
                DropdownMenuGroup { id: "settings", title: rsx! { "Settings" },
                    DropdownMenuItem { label: "Restore" }
                    DropdownMenuCheckboxItem { label: "Notify me", value: true, on_change: |_| {} }
                    DropdownMenuRadioGroup { label: "Model", value: "fast", on_change: |_| {},
                        DropdownMenuRadioItem { label: "Fast", value: "fast" }
                    }
                    DropdownMenuSubMenu { label: "More actions",
                        DropdownMenuItem { label: "Archive" }
                    }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (_, mut rows) = html.split_once("id=\"settings\"").unwrap();
    assert!(rows.contains("data-dropdown-sub-menu-trigger=\"true\""));
    for (role, label) in [
        ("menuitem", "Restore"),
        ("menuitemcheckbox", "Notify me"),
        ("menuitemradio", "Fast"),
        ("menuitem", "More actions"),
    ] {
        let (row, rest) = rows.split_once(label).unwrap();
        assert!(row.contains(&format!("role=\"{role}\"")), "{row}{label}");
        rows = rest;
    }
}
