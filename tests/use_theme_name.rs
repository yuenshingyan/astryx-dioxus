use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Theme, ThemeMode, ThemeName};

#[test]
fn ssr_distinguishes_missing_context_from_a_provider_named_default() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            NameReadout { id: "unscoped" }
            Theme { theme: ThemeName::CORE,
                NameReadout { id: "outer" }
                Theme { theme: ThemeName::new("default")?, NameReadout { id: "inner" } }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("id=\"unscoped\">None</span>"), "{html}");
    assert!(html.contains("id=\"outer\">Some(core)</span>"), "{html}");
    assert!(html.contains("id=\"inner\">Some(default)</span>"), "{html}");
}

#[test]
fn name_stays_the_same_when_mode_and_resolved_token_differ() {
    let mut dom = VirtualDom::new(|| {
        let harbor =
            ThemeName::define_theme("harbor", [("--color-accent", ["#123", "#def"].into())])?;
        rsx! {
            Theme { theme: harbor.clone(), mode: ThemeMode::Light,
                NameReadout { id: "light-name" }
                ResolvedReadout { id: "light-values" }
            }
            Theme { theme: harbor, mode: ThemeMode::Dark,
                NameReadout { id: "dark-name" }
                ResolvedReadout { id: "dark-values" }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("id=\"light-name\">Some(harbor)</span>"),
        "{html}"
    );
    assert!(
        html.contains("id=\"dark-name\">Some(harbor)</span>"),
        "{html}"
    );
    assert!(
        html.contains("id=\"light-values\">light/#123</span>"),
        "{html}"
    );
    assert!(
        html.contains("id=\"dark-values\">dark/#def</span>"),
        "{html}"
    );
}

#[component]
fn NameReadout(id: &'static str) -> Element {
    let name: Option<String> = ThemeName::use_theme_name();
    let value = match name {
        Some(name) => format!("Some({name})"),
        None => "None".to_owned(),
    };
    rsx! { span { id, {value} } }
}

#[component]
fn ResolvedReadout(id: &'static str) -> Element {
    let theme = ThemeName::use_theme().unwrap();
    let mode = match theme.mode() {
        ThemeMode::Light => "light",
        ThemeMode::Dark => "dark",
        ThemeMode::System => "system",
    };
    let accent = theme.token("--color-accent").unwrap();
    rsx! { span { id, "{mode}/{accent}" } }
}
