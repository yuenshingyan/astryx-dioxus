use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Theme, ThemeName};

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
    assert!(html.contains("id=\"unscoped\">No theme</span>"), "{html}");
    assert!(html.contains("id=\"outer\">core</span>"), "{html}");
    assert!(html.contains("id=\"inner\">default</span>"), "{html}");
}

#[component]
fn NameReadout(id: &'static str) -> Element {
    let name = ThemeName::use_theme_name();
    rsx! { span { id, {name.as_deref().unwrap_or("No theme")} } }
}
