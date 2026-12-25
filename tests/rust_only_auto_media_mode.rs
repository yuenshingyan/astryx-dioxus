use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{MediaTheme, MediaThemeFallback, MediaThemeMode};

#[derive(Clone, Default, PartialEq)]
struct Driver {
    step: Rc<Cell<Option<Signal<usize>>>>,
}

fn media_surface(driver: Driver) -> Element {
    let step = use_signal(|| 0);
    driver.step.set(Some(step));
    let (mode, fallback) = match step() {
        0 => (MediaThemeMode::Auto, MediaThemeFallback::Dark),
        1 => (MediaThemeMode::Auto, MediaThemeFallback::Light),
        2 => (MediaThemeMode::Light, MediaThemeFallback::Dark),
        _ => (MediaThemeMode::Off, MediaThemeFallback::Dark),
    };
    rsx! {
        section { style: "background-color: white",
            MediaTheme { mode, fallback, input { value: "Retained content" } }
        }
    }
}

#[test]
fn ssr_keeps_the_media_owner_and_uses_only_the_declared_mode_or_fallback() {
    let driver = Driver::default();
    let mut dom = VirtualDom::new_with_props(media_surface, driver.clone());
    drop(dom.rebuild_to_vec());
    let mut step = driver.step.get().unwrap();
    let initial = render(&dom);
    let owner = initial
        .split_once("data-astryx-media-owner=\"")
        .and_then(|(_, rest)| rest.split_once('"'))
        .map(|(value, _)| value)
        .expect("media owner attribute");
    assert!(!owner.is_empty(), "{initial}");

    for (index, mode, media) in [
        (0, "auto", Some("dark")),
        (1, "auto", Some("light")),
        (2, "light", Some("light")),
        (3, "off", None),
        (0, "auto", Some("dark")),
    ] {
        step.set(index);
        drop(dom.render_immediate_to_vec());
        let html = render(&dom);
        assert!(
            html.contains(&format!("data-astryx-media-owner=\"{owner}\"")),
            "{html}"
        );
        assert!(
            html.contains(&format!("data-astryx-media-mode=\"{mode}\"")),
            "{html}"
        );
        assert!(html.contains("value=\"Retained content\""), "{html}");
        match media {
            Some(media) => assert!(
                html.contains(&format!("data-astryx-media=\"{media}\"")),
                "{html}"
            ),
            None => assert!(!html.contains("data-astryx-media="), "{html}"),
        }
    }
}
