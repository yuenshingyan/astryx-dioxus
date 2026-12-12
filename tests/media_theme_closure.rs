use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    Button, ButtonVariant, MediaTheme, MediaThemeMode, Text, Theme, ThemeMode, ThemeName,
};

fn media_tree((ambient, media): (ThemeMode, MediaThemeMode)) -> Element {
    rsx! {
        Theme { theme: ThemeName::NEUTRAL, mode: ambient,
            MediaTheme { mode: media,
                Text { "Media child" }
                Button { label: "Media action", variant: ButtonVariant::Ghost }
            }
            Text { "Ambient sibling" }
        }
    }
}

#[test]
fn media_children_preserve_the_ambient_theme_and_sibling_in_all_theme_modes() {
    for (ambient, expected) in [
        (ThemeMode::Light, Some("light")),
        (ThemeMode::Dark, Some("dark")),
        (ThemeMode::System, None),
    ] {
        for (media, side) in [
            (MediaThemeMode::Dark, "dark"),
            (MediaThemeMode::Light, "light"),
        ] {
            // Build reactive component props inside the VirtualDom's runtime.
            let mut dom = VirtualDom::new_with_props(media_tree, (ambient, media));
            dom.rebuild_in_place();
            let html = render(&dom);
            assert_eq!(
                html.matches("data-astryx-theme=\"neutral\"").count(),
                1,
                "{html}"
            );
            assert_eq!(html.matches("data-astryx-media=\"").count(), 1, "{html}");
            assert!(
                html.contains(&format!("data-astryx-media=\"{side}\"")),
                "{html}"
            );
            assert!(html.contains("Media child"), "{html}");
            assert!(html.contains("Media action"), "{html}");
            assert!(html.contains("data-variant=\"ghost\""), "{html}");
            let (_, after_media) = html.split_once("Media action").unwrap();
            assert!(after_media.contains("</button>"), "{html}");
            assert!(after_media.contains("</div>"), "{html}");
            assert!(after_media.contains("Ambient sibling"), "{html}");
            assert_eq!(
                html.matches("data-theme=").count(),
                usize::from(expected.is_some()),
                "{html}"
            );
            if let Some(expected) = expected {
                assert!(
                    html.contains(&format!("data-theme=\"{expected}\"")),
                    "{html}"
                );
            }
        }
    }
}
