use dioxus::prelude::*;

#[path = "../examples/showcase/top_nav_heading.rs"]
mod showcase;

fn render_showcase() -> String {
    let mut dom = VirtualDom::new(showcase::TopNavHeadingExamples);
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn navigation<'a>(html: &'a str, label: &str) -> &'a str {
    html.split_once(&format!("aria-label=\"{label}\""))
        .expect("named TopNav")
        .1
        .split_once("</nav>")
        .expect("closed TopNav")
        .0
}

#[test]
fn basic_recipe_has_one_home_link_containing_columns_logo_and_product_name() {
    let html = render_showcase();
    assert!(html.contains("TopNavHeading — Basic"), "{html}");
    let nav = navigation(&html, "Product navigation");
    let slot = nav
        .split_once("astryx-top-nav__heading")
        .expect("heading slot")
        .1;
    assert_eq!(slot.matches("<a ").count(), 1, "{slot}");
    let link = slot.split_once("<a ").expect("home link").1;
    let link = link.split_once("</a>").expect("closed home link").0;
    for marker in [
        "href=\"/\"",
        "astryx-nav-icon",
        "<svg",
        "<rect",
        "M12 3v18",
        "Acme Platform",
    ] {
        assert!(link.contains(marker), "missing {marker}: {link}");
    }
    assert!(link.find("<svg") < link.find("Acme Platform"), "{link}");
    assert!(!slot.contains("<button"), "{slot}");
}

#[test]
fn showcase_recipe_retains_plain_and_linked_compositions_in_order() {
    let html = render_showcase();
    let plain = navigation(&html, "Plain heading example");
    let linked = navigation(&html, "Linked heading example");
    assert!(html.find("Plain heading example") < html.find("Linked heading example"));
    assert!(plain.contains("astryx-top-nav__heading"), "{plain}");
    assert!(plain.contains("astryx-nav-icon"), "{plain}");
    assert!(
        !plain.contains("<a ") && !plain.contains("<button"),
        "{plain}"
    );
    assert_eq!(linked.matches("<a ").count(), 1, "{linked}");
    assert!(!linked.contains("astryx-nav-icon"), "{linked}");
    let link = linked.split_once("<a ").expect("whole heading link").1;
    let link = link
        .split_once("</a>")
        .expect("closed whole heading link")
        .0;
    assert!(link.contains("href=\"/\""), "{link}");
    for row in [plain, link] {
        assert!(row.contains("Acme Platform"), "{row}");
        assert!(row.contains("viewBox=\"0 0 24 24\""), "{row}");
        assert!(row.contains("stroke-width=\"1.5\""), "{row}");
        assert!(row.contains("M3.75 6A2.25"), "{row}");
        assert!(row.find("<svg") < row.find("Acme Platform"), "{row}");
        assert!(!row.contains("aria-haspopup"), "{row}");
    }
}
