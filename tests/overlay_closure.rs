use dioxus::prelude::*;

#[path = "../examples/showcase/overlay.rs"]
mod showcase;

use showcase::OverlayExamples;

fn render_examples() -> String {
    let mut dom = VirtualDom::new(OverlayExamples);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn example<'a>(html: &'a str, id: &str) -> &'a str {
    html.split_once(&format!("id=\"{id}\""))
        .expect("named showcase surface")
        .1
        .split("<h3")
        .next()
        .expect("example content")
}

#[test]
fn bottom_strip_showcase_keeps_supporting_text_inside_the_scrim() {
    let html = render_examples();
    assert!(html.contains("Overlay — Bottom Strip"), "{html}");
    let strip = example(&html, "overlay-strip");
    for expected in [
        "data-position=\"bottom\"",
        "data-align=\"start\"",
        "data-reveal=\"open\"",
        "data-type=\"body\"",
        "data-type=\"supporting\"",
        "data-color=\"inherit\"",
        "Weekly product highlights",
        "12 updates across templates and tokens",
    ] {
        assert!(strip.contains(expected), "missing {expected}: {strip}");
    }
    assert!(
        strip.find("Product highlight preview").unwrap()
            < strip.find("astryx-overlay-scrim").unwrap()
    );
    assert!(
        strip.find("astryx-overlay-scrim").unwrap()
            < strip.find("Weekly product highlights").unwrap()
    );
    assert!(strip.find("Weekly product highlights").unwrap() < strip.find("12 updates").unwrap());
}

#[test]
fn hover_reveal_showcase_has_a_keyboard_entry_before_its_action() {
    let html = render_examples();
    assert!(html.contains("Overlay — Hover Reveal"), "{html}");
    let hover = example(&html, "overlay-hover");
    for expected in [
        "tabindex=\"0\"",
        "data-reveal=\"hover\"",
        "data-align=\"center\"",
        "data-position=\"fill\"",
        "Quick view",
        "<button",
    ] {
        assert!(hover.contains(expected), "missing {expected}: {hover}");
    }
    assert!(hover.find("tabindex=\"0\"").unwrap() < hover.find("astryx-overlay-scrim").unwrap());
    assert!(hover.find("Workspace preview").unwrap() < hover.find("Quick view").unwrap());
}

#[test]
fn always_visible_showcase_centers_the_action_and_supporting_heading() {
    let html = render_examples();
    let showcase = example(&html, "overlay-showcase");
    for expected in [
        "data-reveal=\"open\"",
        "data-position=\"fill\"",
        "data-align=\"center\"",
        "data-type=\"supporting\"",
        "astryx-text--weight-bold",
        "Design system foundations",
        "Open gallery",
    ] {
        assert!(
            showcase.contains(expected),
            "missing {expected}: {showcase}"
        );
    }
    assert!(
        showcase.find("Abstract landscape").unwrap()
            < showcase.find("astryx-overlay-scrim").unwrap()
    );
    assert!(
        showcase.find("Design system foundations").unwrap()
            < showcase.find("Open gallery").unwrap()
    );
}
