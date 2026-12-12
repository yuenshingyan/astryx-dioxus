use dioxus::prelude::*;
use dioxus_ssr::render_element;

use astryx_dioxus::TopNavMegaMenuFeaturedCard;

#[test]
fn title_only_omits_optional_content() {
    let html = render_element(rsx! { TopNavMegaMenuFeaturedCard { title: "News" } });
    assert!(html.contains(">News</span>"), "{html}");
    for unexpected in ["<img", "__description", "<a "] {
        assert!(
            !html.contains(unexpected),
            "unexpected {unexpected}: {html}"
        );
    }
}

#[test]
fn decorative_image_and_label_without_destination() {
    let html = render_element(rsx! {
        TopNavMegaMenuFeaturedCard { id: "featured", title: "News", image: "/scene.png", link_label: "Read",
            span { "Extra" }
        }
    });
    for expected in [
        "id=\"featured\"",
        "alt=\"\"",
        "role=\"presentation\"",
        "aria-hidden=\"true\"",
        "Extra",
    ] {
        assert!(html.contains(expected), "missing {expected}: {html}");
    }
    assert!(!html.contains("<a "), "{html}");
}

#[test]
fn explicit_empty_and_whitespace_alt_are_decorative() {
    for alt in ["", "   "] {
        let html = render_element(rsx! {
            TopNavMegaMenuFeaturedCard {
                title: "News", description: "The title and description carry the meaning.",
                image: "/scene.png", image_alt: alt,
            }
        });
        let (_, after_image_start) = html.split_once("<img ").expect("missing image");
        let (image, _) = after_image_start.split_once('>').expect("unclosed image");
        for expected in ["alt=\"\"", "role=\"presentation\"", "aria-hidden=\"true\""] {
            assert!(image.contains(expected), "missing {expected}: {html}");
        }
        assert!(html.contains(">News</span>"), "{html}");
        assert!(
            html.contains(">The title and description carry the meaning.</span>"),
            "{html}"
        );
    }
}

#[test]
fn empty_optional_values_do_not_create_image_description_or_cta() {
    for (label, href) in [
        ("", "/news"),
        ("Read", ""),
        ("   ", "/news"),
        ("Read", "   "),
    ] {
        let html = render_element(rsx! {
            TopNavMegaMenuFeaturedCard {
                title: "News", description: "", image: "   ",
                link_label: label, link_href: href,
                small { "Caller content without optional body fields" }
            }
        });
        for unexpected in ["<img", "__description", "<a "] {
            assert!(
                !html.contains(unexpected),
                "unexpected {unexpected}: {html}"
            );
        }
        let title = html.find(">News</span>").expect("missing title");
        let child = html
            .find(">Caller content without optional body fields</small>")
            .expect("missing caller content");
        assert!(title < child, "{html}");
    }
}

#[test]
fn destination_without_label_does_not_render_a_link() {
    let html = render_element(rsx! {
        TopNavMegaMenuFeaturedCard { title: "News", link_href: "/news" }
    });
    assert!(!html.contains("<a "), "{html}");
}

#[test]
fn informative_image_and_complete_link_follow_content_order() {
    let html = render_element(rsx! {
        TopNavMegaMenuFeaturedCard {
            title: "News", description: "Release notes", image: "/scene.png",
            image_alt: "City skyline", link_label: "Read", link_href: "/news",
            small { "Updated weekly" }
        }
    });
    let (_, after_image_start) = html.split_once("<img ").expect("missing image");
    let (image, _) = after_image_start.split_once('>').expect("unclosed image");
    assert!(image.contains("alt=\"City skyline\""), "{html}");
    assert!(
        !image.contains("role=") && !image.contains("aria-hidden"),
        "{html}"
    );
    assert!(html.contains("aria-hidden=\"true\">→"), "{html}");

    let positions = [
        "<img ",
        ">News<",
        ">Release notes<",
        "href=\"/news\"",
        ">Read<",
        ">Updated weekly<",
    ]
    .map(|part| {
        html.find(part)
            .unwrap_or_else(|| panic!("missing {part}: {html}"))
    });
    assert!(positions.windows(2).all(|pair| pair[0] < pair[1]), "{html}");
}
