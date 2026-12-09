use dioxus::prelude::*;
use dioxus_ssr::{render, render_element};

use astryx_dioxus::{
    DropdownMenu, DropdownMenuCheckboxItem, DropdownMenuGroup, DropdownMenuItem,
    DropdownMenuItemData, DropdownMenuOption, DropdownMenuRadioGroup, DropdownMenuRadioItem,
    DropdownMenuSubMenu,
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
fn untitled_group_preserves_a_caller_supplied_label() {
    let html = render_element(rsx! {
        DropdownMenuGroup { "aria-label": "History", DropdownMenuItem { label: "Restore" } }
    });
    let (root, _) = html.split_once('>').unwrap();
    assert!(root.contains("role=\"group\"") && root.contains("aria-label=\"History\""));
    assert!(!html.contains("aria-labelledby") && !html.contains("section-heading"));
}

#[test]
fn data_sections_share_compound_heading_markup_and_unnamed_behavior() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            DropdownMenu { label: "Data", items: vec![
                DropdownMenuOption::Section {
                    id: Some("history".into()), title: Some("History".into()),
                    items: vec![DropdownMenuOption::Item(DropdownMenuItemData::new("Restore"))],
                },
                DropdownMenuOption::Section {
                    id: None, title: None,
                    items: vec![DropdownMenuOption::Item(DropdownMenuItemData::new("Archive"))],
                },
            ] }
            DropdownMenu { label: "Compound",
                DropdownMenuGroup { title: rsx! { "History" }, DropdownMenuItem { label: "Restore" } }
                DropdownMenuGroup { DropdownMenuItem { label: "Archive" } }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let groups: Vec<_> = html.split("<div role=\"group\"").skip(1).collect();
    assert_eq!(groups.len(), 4, "{html}");
    let heading_markup: Vec<_> = [groups[0], groups[2]]
        .into_iter()
        .map(|group| {
            let (root, content) = group.split_once('>').unwrap();
            let heading_id = root
                .split_once("aria-labelledby=\"")
                .unwrap()
                .1
                .split('"')
                .next()
                .unwrap();
            let prefix = format!("<div id=\"{heading_id}\"");
            assert!(content.starts_with(&prefix), "{content}");
            let heading = content
                .strip_prefix(&prefix)
                .unwrap()
                .split_once("</div>")
                .unwrap()
                .0;
            assert_eq!(
                heading,
                " class=\"astryx-dropdown-menu-section-heading\">History"
            );
            assert!(content.find("History").unwrap() < content.find("Restore").unwrap());
            heading
        })
        .collect();
    assert_eq!(heading_markup[0], heading_markup[1]);
    for group in [groups[1], groups[3]] {
        let (root, content) = group.split_once('>').unwrap();
        assert!(!root.contains("aria-label"), "{root}");
        assert!(!content.contains("section-heading"), "{content}");
        assert!(content.contains("Archive"));
    }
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
