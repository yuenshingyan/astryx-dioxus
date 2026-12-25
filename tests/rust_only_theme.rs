use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{ResolvedTheme, Theme, ThemeMode, ThemeName};

#[test]
fn ssr_distinguishes_unscoped_name_from_system_and_forced_providers() {
    let mut dom = VirtualDom::new(|| {
        rsx! {
            Readout { id: "root" }
            Theme { theme: ThemeName::CORE,
                Readout { id: "page" }
            }
            Theme { theme: ThemeName::ASTRYX, mode: ThemeMode::Dark,
                Readout { id: "forced" }
                Theme { theme: ThemeName::NEUTRAL,
                    Readout { id: "preference" }
                }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    for expected in [
        "id=\"root\">absent/default/light</span>",
        "id=\"page\">core/core/light</span>",
        "id=\"forced\">astryx/astryx/dark</span>",
        "id=\"preference\">neutral/neutral/light</span>",
    ] {
        assert!(html.contains(expected), "Missing {expected}: {html}");
    }
}

#[component]
fn Readout(id: &'static str) -> Element {
    let name = ThemeName::use_theme_name();
    let name = name.as_deref().unwrap_or("absent");
    let theme = ThemeName::use_theme().unwrap();
    let resolved_name = theme.name();
    let mode = match theme.mode() {
        ThemeMode::Light => "light",
        ThemeMode::Dark => "dark",
        ThemeMode::System => panic!("expected an effective scheme"),
    };
    rsx! { span { id, "{name}/{resolved_name}/{mode}" } }
}

#[derive(Clone, Default, PartialEq)]
struct Probe {
    step: Rc<Cell<Option<Signal<usize>>>>,
    resolved: Rc<RefCell<Option<ResolvedTheme>>>,
}

fn drive(probe: Probe) -> Element {
    let step = use_signal(|| 0);
    probe.step.set(Some(step));
    let step = step();
    let mode = match step {
        0 => ThemeMode::System,
        1 => ThemeMode::Light,
        _ => ThemeMode::Dark,
    };
    let theme = ThemeName::define_theme("paired", [("--color-accent", ["#123", "#def"].into())])?;
    rsx! { Theme { theme, mode, Capture { probe, step } } }
}

#[component]
fn Capture(probe: Probe, step: usize) -> Element {
    let theme = ThemeName::use_theme().unwrap();
    *probe.resolved.borrow_mut() = Some(theme);
    rsx! { span { "{step}" } }
}

#[test]
fn switching_to_forced_light_keeps_the_map_when_system_already_resolves_light() {
    let probe = Probe::default();
    let mut dom = VirtualDom::new_with_props(drive, probe.clone());
    drop(dom.rebuild_to_vec());
    let system = probe.resolved.borrow_mut().take().unwrap();
    let mut step = probe.step.get().unwrap();
    step.set(1);
    drop(dom.render_immediate_to_vec());
    let light = probe.resolved.borrow_mut().take().unwrap();
    step.set(2);
    drop(dom.render_immediate_to_vec());
    let dark = probe.resolved.borrow_mut().take().unwrap();

    assert!(std::ptr::eq(system.tokens(), light.tokens()));
    assert_eq!(light.token("--color-accent"), Some("#123"));
    assert!(!std::ptr::eq(light.tokens(), dark.tokens()));
    assert_eq!(dark.token("--color-accent"), Some("#def"));
}
