use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    MediaTheme, MediaThemeMode, ResolvedTheme, ResolvedThemeMode, Theme, ThemeMode, ThemeName,
    resolve_theme_tokens,
};

#[test]
fn default_and_nearest_open_name_have_only_effective_modes() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            ThemeReadout {}
            Theme { theme: ThemeName::new("outside_73")?, mode: ThemeMode::Dark,
                ThemeReadout {}
                Theme { theme: ThemeName::new("inside-124")?, mode: ThemeMode::Light,
                    ThemeReadout {}
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for readout in [
        "default/light/#0064E0/286/6b4a906820df9486",
        "outside_73/dark/#0171E3/286/ab3a2bf62f2a7baa",
        "inside-124/light/#0064E0/286/6b4a906820df9486",
    ] {
        assert!(html.contains(readout), "Missing {readout}: {html}");
    }
}

#[component]
fn ThemeReadout() -> Element {
    let theme = ThemeName::use_theme().unwrap();
    let name = theme.name();
    let mode = match theme.mode() {
        ThemeMode::Light => "light",
        ThemeMode::Dark => "dark",
        ThemeMode::System => panic!("use_theme must resolve System"),
    };
    let color = theme.token("--color-accent").unwrap();
    let count = theme.tokens().len();
    // Compare the complete sorted map with the standalone resolver at the pin.
    let fingerprint = theme
        .tokens()
        .iter()
        .flat_map(|(name, value)| {
            name.bytes()
                .chain([b'\t'])
                .chain(value.bytes())
                .chain([b'\n'])
        })
        .fold(0xcbf29ce484222325_u64, |hash, byte| {
            (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3)
        });
    rsx! { span { "{name}/{mode}/{color}/{count}/{fingerprint:016x}" } }
}

#[derive(Clone, Default, PartialEq)]
struct Probe {
    step: Rc<Cell<Option<Signal<usize>>>>,
    snapshots: Rc<RefCell<Vec<ResolvedTheme>>>,
}

fn drive_probe(probe: Probe) -> Element {
    let step = use_signal(|| 0);
    probe.step.set(Some(step));
    let step = step();
    let mode = if step < 2 {
        ThemeMode::Light
    } else {
        ThemeMode::Dark
    };
    let name = if step < 3 { "test-lagoon" } else { "test-cove" };
    let spacing = if step < 4 { "2rem" } else { "3rem" };
    let theme = ThemeName::define_theme(
        name,
        [
            ("--color-accent", ["#123456", "#ABCDEF"].into()),
            ("--spacing-4", spacing.into()),
            (
                "--derived",
                "var(--absent, var(--focus-outline-color))".into(),
            ),
            (
                "--fixed-pair",
                "light-dark(rgb(1, 2, 3), rgb(4, 5, 6))".into(),
            ),
            ("--mix", "color-mix(in srgb, var(--derived), white)".into()),
        ],
    )?
    .with_motion("expressive".parse()?, 1.17);
    rsx! { Theme { theme, mode, Snapshot { probe, step } } }
}

#[component]
fn Snapshot(probe: Probe, step: usize) -> Element {
    let theme = ThemeName::use_theme().unwrap();
    probe.snapshots.borrow_mut().push(theme);
    rsx! { span { "{step}" } }
}

#[test]
fn standalone_resolver_matches_ambient_hook_under_a_dark_media_surface() {
    let theme = ThemeName::define_theme(
        "ambient-test",
        [
            ("--color-text-primary", ["#123456", "#ABCDEF"].into()),
            ("--alias", "var(--color-text-primary)".into()),
        ],
    )
    .unwrap();
    let light = resolve_theme_tokens(Some(&theme), ResolvedThemeMode::Light);
    let dark = resolve_theme_tokens(Some(&theme), ResolvedThemeMode::Dark);
    let defaults = resolve_theme_tokens(None, ResolvedThemeMode::Dark);
    assert_eq!(light["--alias"], "#123456");
    assert_eq!(dark["--alias"], "#ABCDEF");
    assert_eq!(defaults["--color-text-primary"], "#DFE2E5");
    assert!(!defaults.contains_key("--alias"));

    let probe = Probe::default();
    let mut dom = VirtualDom::new_with_props(
        |(theme, probe): (ThemeName, Probe)| {
            rsx! {
                Theme { theme, mode: ThemeMode::Light,
                    MediaTheme { mode: MediaThemeMode::Dark,
                        Snapshot { probe, step: 0 }
                    }
                }
            }
        },
        (theme, probe.clone()),
    );
    dom.rebuild_in_place();
    assert!(render(&dom).contains("data-astryx-media=\"dark\""));
    let snapshots = probe.snapshots.borrow();
    let snapshot = snapshots.last().unwrap();
    assert!(snapshot.mode() == ThemeMode::Light);
    assert_eq!(snapshot.token("--color-text-primary"), Some("#123456"));
    assert_eq!(snapshot.tokens(), &light);
}

#[test]
fn token_map_merges_and_resolves_values_and_is_stable_for_the_same_key() {
    let probe = Probe::default();
    let mut dom = VirtualDom::new_with_props(drive_probe, probe.clone());
    drop(dom.rebuild_to_vec());
    let mut step = probe.step.get().unwrap();
    let mut snapshots = vec![probe.snapshots.borrow().last().unwrap().clone()];
    for next in 1..=4 {
        probe.snapshots.borrow_mut().clear();
        step.set(next);
        drop(dom.render_immediate_to_vec());
        snapshots.push(probe.snapshots.borrow().last().unwrap().clone());
    }
    let [light, same, dark, renamed, updated] = snapshots.as_slice() else {
        unreachable!("one snapshot per input state");
    };
    assert!(std::ptr::eq(light.tokens(), same.tokens()));
    assert!(!std::ptr::eq(same.tokens(), dark.tokens()));
    assert!(!std::ptr::eq(dark.tokens(), renamed.tokens()));
    assert_eq!(renamed.name(), "test-cove");
    assert_eq!(dark.tokens(), renamed.tokens());
    assert!(!std::ptr::eq(renamed.tokens(), updated.tokens()));
    assert_eq!(updated.name(), renamed.name());
    assert_eq!(updated.token("--spacing-4"), Some("3rem"));
    assert_eq!(
        light.token("--color-data-categorical-blue"),
        Some("#0171E3")
    );
    assert_eq!(light.token("--spacing-3"), Some("0.75rem"));
    assert_eq!(light.token("--spacing-4"), Some("2rem"));
    assert_eq!(light.token("--duration-medium"), Some("480ms"));
    assert_eq!(light.token("--missing"), None);
    for (theme, derived, pair, mixed) in [
        (light, "#123456", "rgb(1, 2, 3)", "#899AAB"),
        (dark, "#ABCDEF", "rgb(4, 5, 6)", "#D5E6F7"),
    ] {
        assert_eq!(theme.token("--derived"), Some(derived));
        assert_eq!(theme.token("--fixed-pair"), Some(pair));
        assert_eq!(theme.token("--mix"), Some(mixed));
        for (name, value) in theme.tokens() {
            assert_eq!(theme.token(name), Some(value.as_str()), "{name}");
        }
    }
}
