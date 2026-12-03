use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::FileInput;

fn render_input(component: fn() -> Element) -> String {
    let mut dom = VirtualDom::new(component);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn placeholders_follow_multiplicity_unless_caller_overrides_them() {
    for (is_multiple, placeholder, expected) in [
        (false, None, "Choose file"),
        (true, None, "Choose files"),
        (false, Some("Choose evidence".to_owned()), "Choose evidence"),
        (true, Some("Choose evidence".to_owned()), "Choose evidence"),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |element: Element| element,
            rsx! { FileInput { label: "Evidence", is_multiple, placeholder } },
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        assert!(html.contains(&format!(">{expected}</span>")), "{html}");
        assert!(html.contains("aria-label=\"Evidence\""), "{html}");
        assert_eq!(html.contains(" multiple"), is_multiple, "{html}");
    }
}

#[test]
fn hidden_label_and_description_keep_their_accessible_associations() {
    let html = render_input(|| {
        rsx! {
            FileInput { label: "Evidence", is_label_hidden: true,
                description: "Attach the original document.",
                label_tooltip: "Only local files are selected.",
                accept: "application/x-vendor-custom,.unlisted,image/*",
            }
        }
    });
    let input = html
        .split('<')
        .find(|tag| tag.starts_with("input "))
        .unwrap();
    let id = input
        .split("id=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert!(html.contains(&format!("for=\"{id}\"")), "{html}");
    assert!(html.contains("data-label-hidden=\"true\""), "{html}");
    assert!(input.contains("aria-label=\"Evidence\""), "{input}");
    let described_by = input
        .split("aria-describedby=\"")
        .nth(1)
        .unwrap()
        .split('"')
        .next()
        .unwrap();
    assert!(html.contains(&format!("id=\"{described_by}\"")), "{html}");
    assert!(html.contains("Attach the original document."), "{html}");
    assert!(html.contains("Only local files are selected."), "{html}");
    assert!(
        input.contains("accept=\"application/x-vendor-custom,.unlisted,image/*\""),
        "{input}"
    );
    assert!(!input.contains("directory"), "{input}");
}
