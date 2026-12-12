use dioxus::prelude::*;
use dioxus_ssr::render;

#[path = "../examples/showcase/token.rs"]
mod token_showcase;

use token_showcase::TokenExamples;

fn showcase_html() -> String {
    let mut dom = VirtualDom::new(|| rsx! { TokenExamples {} });
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn category_recipe_preserves_pinned_labels_tones_and_decorative_artwork() {
    let html = showcase_html();
    let recipe = html
        .split_once("id=\"token-icon\"")
        .unwrap()
        .1
        .split_once("<h3")
        .unwrap()
        .0;
    assert!(recipe.contains("Icons identify the token category"));
    assert_eq!(recipe.matches("class=\"astryx-token ").count(), 4);
    assert_eq!(recipe.matches("aria-hidden=\"true\"").count(), 8);
    assert_eq!(recipe.matches("stroke-width=\"1.5\"").count(), 4);
    assert_eq!(recipe.matches("viewBox=\"0 0 24 24\"").count(), 4);
    assert!(!recipe.contains("<button") && !recipe.contains("<a "));
    let mut remaining = recipe;
    for (label, tone, path) in [
        ("Sarah Chen", "blue", "M15.75 6a3.75"),
        ("Featured", "yellow", "M11.48 3.499a.562"),
        ("Design", "purple", "M9.568 3H5.25"),
        ("Verified", "green", "M9 12.75 11.25 15"),
    ] {
        remaining = remaining
            .split_once(&format!("data-color=\"{tone}\""))
            .unwrap()
            .1;
        let artwork = remaining.find(path).unwrap();
        let label = remaining.find(&format!(">{label}</span>")).unwrap();
        assert!(artwork < label, "The {tone} icon precedes its label");
        remaining = &remaining[label..];
    }
}

#[test]
fn removable_recipe_starts_with_six_named_selections_and_empty_undo_history() {
    let html = showcase_html();
    let recipe = html
        .split_once("id=\"token-removable\"")
        .unwrap()
        .1
        .split_once("<h3")
        .unwrap()
        .0;
    assert!(recipe.find("Active filters") < recipe.find("Selected recipients"));
    assert_eq!(recipe.matches("class=\"astryx-token ").count(), 6);
    assert_eq!(recipe.matches("class=\"astryx-token__remove\"").count(), 6);
    for label in [
        "Status: Open",
        "Priority: High",
        "Team: Design",
        "Sarah Chen",
        "Alex Rivera",
        "Jordan Lee",
    ] {
        let remove = format!("aria-label=\"Remove {label}\"");
        assert_eq!(recipe.matches(&remove).count(), 1, "{label}");
        assert!(recipe.contains(&format!(">{label}</span>")));
    }
    assert_eq!(recipe.matches("data-size=\"xsm\"").count(), 6);
    assert_eq!(recipe.matches("stroke-linejoin=\"round\"").count(), 6);
    assert_eq!(recipe.matches("d=\"M18 6 6 18\"").count(), 6);
    assert_eq!(recipe.matches("d=\"m6 6 12 12\"").count(), 6);
    assert!(!recipe.contains("m6 6 12 12M18 6 6 18"));
    let undo = recipe.split_once("Undo last removal").unwrap().0;
    assert!(undo.rsplit_once("<button ").unwrap().1.contains("disabled"));
    assert!(!recipe.contains("Last removed:"));
}
