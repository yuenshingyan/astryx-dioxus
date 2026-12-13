use dioxus::prelude::*;
use dioxus_ssr::render;

#[path = "../examples/showcase/power_search.rs"]
mod power_search;

fn showcase_html() -> String {
    let mut dom = VirtualDom::new(power_search::PowerSearchExamples);
    dom.rebuild_in_place();
    render(&dom)
}

fn example<'a>(html: &'a str, heading: &str) -> &'a str {
    html.split(&format!("<h3>{heading}</h3>"))
        .nth(1)
        .unwrap_or_else(|| panic!("missing showcase heading: {heading}"))
        .split("<h3>")
        .next()
        .unwrap()
}

#[test]
fn preset_filters_render_initial_status_and_priority_tokens() {
    let html = showcase_html();
    let preset = example(&html, "PowerSearch — Preset Filters");
    assert!(preset.contains("Status is Open"), "{preset}");
    assert!(preset.contains("Priority is High"), "{preset}");
    assert!(!preset.contains("Title contains dashboard"), "{preset}");
    assert!(preset.contains("role=\"combobox\""), "{preset}");
}

#[test]
fn showcase_renders_prepopulated_enum_and_text_filters() {
    let html = showcase_html();
    let basic = example(&html, "PowerSearch");
    assert!(basic.contains("Status is Open"), "{basic}");
    assert!(basic.contains("Title contains dashboard"), "{basic}");
    assert!(!basic.contains("Priority is High"), "{basic}");
    assert!(basic.contains("placeholder=\"Search by status, title...\""));
}

#[test]
fn full_featured_starts_empty_and_books_show_all_five_rows() {
    let html = showcase_html();
    let full = example(&html, "PowerSearch — Full Featured");
    assert!(full.contains("role=\"combobox\""), "{full}");
    assert!(!full.contains("astryx-token__"), "{full}");
    let books = example(&html, "PowerSearch — Search with Table");
    let body = books.split("<tbody>").nth(1).unwrap();
    let body = body.split("</tbody>").next().unwrap();
    assert_eq!(body.matches("<tr").count(), 5, "{body}");
    for title in [
        "Dune",
        "Pride and Prejudice",
        "1984",
        "The Hobbit",
        "Sapiens",
    ] {
        assert!(body.contains(title), "missing {title}: {body}");
    }
    assert!(books.contains(">5 results<"), "{books}");
}
