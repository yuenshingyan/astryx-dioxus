use dioxus::prelude::*;

use astryx_dioxus::{
    HStack, IconFactory, IconRequest, SpacingStep, StackCrossAlignment, Text, TextColor, TextType,
    Theme, ThemeMode, ThemeName, VStack, use_icon,
};

fn check_badge(_: IconRequest) -> Element {
    rsx! { svg { xmlns: "http://www.w3.org/2000/svg", view_box: "0 0 24 24", fill: "currentColor", width: "1em", height: "1em", "aria-hidden": "true", "data-slot": "icon",
        path { fill_rule: "evenodd", clip_rule: "evenodd", d: "M8.603 3.799A4.49 4.49 0 0 1 12 2.25c1.357 0 2.573.6 3.397 1.549a4.49 4.49 0 0 1 3.498 1.307 4.491 4.491 0 0 1 1.307 3.497A4.49 4.49 0 0 1 21.75 12a4.49 4.49 0 0 1-1.549 3.397 4.491 4.491 0 0 1-1.307 3.497 4.491 4.491 0 0 1-3.497 1.307A4.49 4.49 0 0 1 12 21.75a4.49 4.49 0 0 1-3.397-1.549 4.49 4.49 0 0 1-3.498-1.306 4.491 4.491 0 0 1-1.307-3.498A4.49 4.49 0 0 1 2.25 12c0-1.357.6-2.573 1.549-3.397a4.49 4.49 0 0 1 1.307-3.497 4.49 4.49 0 0 1 3.497-1.307Zm7.007 6.387a.75.75 0 1 0-1.22-.872l-3.236 4.53L9.53 12.22a.75.75 0 0 0-1.06 1.06l2.25 2.25a.75.75 0 0 0 1.14-.094l3.75-5.25Z" }
    } }
}
fn exclamation_circle(_: IconRequest) -> Element {
    rsx! { svg { xmlns: "http://www.w3.org/2000/svg", view_box: "0 0 24 24", fill: "currentColor", width: "1em", height: "1em", "aria-hidden": "true", "data-slot": "icon",
        path { fill_rule: "evenodd", clip_rule: "evenodd", d: "M2.25 12c0-5.385 4.365-9.75 9.75-9.75s9.75 4.365 9.75 9.75-4.365 9.75-9.75 9.75S2.25 17.385 2.25 12ZM12 8.25a.75.75 0 0 1 .75.75v3.75a.75.75 0 0 1-1.5 0V9a.75.75 0 0 1 .75-.75Zm0 8.25a.75.75 0 1 0 0-1.5.75.75 0 0 0 0 1.5Z" }
    } }
}
fn no_symbol(_: IconRequest) -> Element {
    rsx! { svg { xmlns: "http://www.w3.org/2000/svg", view_box: "0 0 24 24", fill: "currentColor", width: "1em", height: "1em", "aria-hidden": "true", "data-slot": "icon",
        path { fill_rule: "evenodd", clip_rule: "evenodd", d: "m6.72 5.66 11.62 11.62A8.25 8.25 0 0 0 6.72 5.66Zm10.56 12.68L5.66 6.72a8.25 8.25 0 0 0 11.62 11.62ZM5.105 5.106c3.807-3.808 9.98-3.808 13.788 0 3.808 3.807 3.808 9.98 0 13.788-3.807 3.808-9.98 3.808-13.788 0-3.808-3.807-3.808-9.98 0-13.788Z" }
    } }
}

#[component]
pub(super) fn UseIconHookUsage() -> Element {
    let mode = ThemeName::use_theme().map_or(ThemeMode::Light, |theme| theme.mode());
    let theme = use_hook(|| {
        ThemeName::new("status-icons-docs")
            .map_err(|err| err.to_string())
            .and_then(|theme| {
                theme
                    .with_icon_factories([
                        ("success".into(), check_badge as IconFactory),
                        ("warning".into(), exclamation_circle as IconFactory),
                        ("error".into(), no_symbol as IconFactory),
                    ])
                    .map_err(|err| err.to_string())
            })
    });
    let theme = match theme {
        Ok(theme) => theme,
        Err(err) => {
            return rsx! { p { role: "alert", "Status icon theme configuration failed: {err}" } };
        }
    };
    rsx! {
        section { id: "use-icon-hook-usage",
            h3 { "useIcon — Status Row" }
            VStack { gap: SpacingStep::Four,
                VStack { id: "use-icon-current-theme", gap: SpacingStep::Two,
                    Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Current theme" }
                    StatusRow {}
                }
                Theme { theme, mode,
                    VStack { id: "use-icon-overridden-theme", gap: SpacingStep::Two,
                        Text { text_type: TextType::SUPPORTING, color: TextColor::SECONDARY, "Theme with its own status icons" }
                        StatusRow {}
                    }
                }
            }
        }
    }
}

#[component]
fn StatusRow() -> Element {
    let success = use_icon("success");
    let warning = use_icon("warning");
    let error = use_icon("error");
    rsx! { HStack { gap: SpacingStep::Four,
        HStack { gap: SpacingStep::One, v_align: StackCrossAlignment::Center, {success} Text { "Passed" } }
        HStack { gap: SpacingStep::One, v_align: StackCrossAlignment::Center, {warning} Text { "Flaky" } }
        HStack { gap: SpacingStep::One, v_align: StackCrossAlignment::Center, {error} Text { "Failed" } }
    } }
}
