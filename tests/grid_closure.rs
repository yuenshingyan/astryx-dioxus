use dioxus::prelude::*;

#[path = "../examples/showcase/grid.rs"]
mod showcase;

use showcase::GridExamples;

fn render_examples() -> String {
    let mut dom = VirtualDom::new(|| rsx! { GridExamples {} });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

fn pattern<'a>(html: &'a str, title: &str) -> &'a str {
    html.split("<h3>")
        .find(|section| section.starts_with(&format!("{title}</h3>")))
        .expect("named Grid pattern")
}

#[test]
fn grid_showcase_keeps_twelve_direct_default_cards_in_three_columns() {
    let html = render_examples();
    let grid = pattern(&html, "Grid");
    for attribute in [
        "id=\"grid-fixed\"",
        "--_grid-columns:repeat(3, 1fr);",
        "--_grid-row-gap:var(--spacing-2);",
        "--_grid-column-gap:var(--spacing-2);",
        "width:400px;",
    ] {
        assert!(grid.contains(attribute), "missing {attribute}: {grid}");
    }
    let cards: Vec<_> = grid.split("class=\"astryx-card ").skip(1).collect();
    assert_eq!(cards.len(), 12);
    for (index, card) in cards.iter().enumerate() {
        assert!(card.contains("data-variant=\"default\""));
        assert!(card.contains(&format!(">Item {}</div>", index + 1)));
        assert!(!card.contains("--_card-height:"));
    }
    assert_eq!(grid.matches("<div").count(), 13, "no item wrappers");
    assert!(!grid.contains("astryx-grid-span"));
    assert!(!grid.contains("role="));
    assert!(!grid.contains("tabindex="));
}

#[test]
fn grid_column_spanning_keeps_featured_rows_and_full_width_summary() {
    let html = render_examples();
    let grid = pattern(&html, "Grid — Column Spanning");
    for attribute in [
        "id=\"grid-with-span\"",
        "--_grid-columns:repeat(3, 1fr);",
        "--_grid-row-gap:var(--spacing-4);",
        "--_grid-column-gap:var(--spacing-4);",
        "width:100%;max-width:500px;",
    ] {
        assert!(grid.contains(attribute), "missing {attribute}: {grid}");
    }
    assert_eq!(grid.matches("class=\"astryx-grid-span ").count(), 2);
    let (_, first_span) = grid.split_once("class=\"astryx-grid-span ").unwrap();
    assert!(first_span.starts_with("\" style=\"grid-row:span 2;\""));
    let (_, last_span) = first_span.split_once("class=\"astryx-grid-span ").unwrap();
    assert!(last_span.starts_with("\" style=\"grid-column:1 / -1;\""));
    assert!(!grid.contains("--_grid-rows:"), "rows remain content-sized");
    let cards: Vec<_> = grid.split("class=\"astryx-card ").skip(1).collect();
    let expected = [
        (
            "cyan",
            "Featured Release",
            "Astryx 4.0 is now available with new layout primitives, refreshed tokens, and improved theming support across the system.",
        ),
        ("default", "Components", "54 available"),
        ("default", "Templates", "28 available"),
        ("default", "Tokens", "120 defined"),
        ("default", "Themes", "6 published"),
        ("default", "Icons", "312 available"),
        ("default", "Patterns", "18 documented"),
        ("default", "Contributors", "42 active"),
        (
            "cyan",
            "Community Showcase",
            "See how teams are building with Astryx across the organization",
        ),
    ];
    assert_eq!(cards.len(), expected.len());
    for (card, (variant, title, detail)) in cards.iter().zip(expected) {
        assert!(card.contains(&format!("data-variant=\"{variant}\"")));
        assert!(!card.contains("--_card-height:"));
        let texts: Vec<_> = card.split("class=\"astryx-text ").skip(1).collect();
        assert_eq!(texts.len(), 2, "{title}");
        for (text, text_type, content) in
            [(texts[0], "label", title), (texts[1], "supporting", detail)]
        {
            assert!(
                text.contains(&format!("data-type=\"{text_type}\"")),
                "{title}"
            );
            assert!(
                text.contains(&format!(">{content}</span>")),
                "{title}: {text}"
            );
        }
    }
    assert_eq!(grid.matches("class=\"astryx-stack ").count(), 2);
    assert_eq!(grid.matches("--_stack-gap:var(--spacing-1)").count(), 2);
    assert!(!grid.contains("role="));
    assert!(!grid.contains("tabindex="));
}
