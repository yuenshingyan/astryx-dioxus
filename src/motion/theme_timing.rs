// Adapted from Astryx motion/themeTiming.ts. See THIRD_PARTY_NOTICES.md.
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement};

pub(crate) struct TimingFallback<'a> {
    pub(crate) duration: &'a str,
    pub(crate) milliseconds: f64,
    pub(crate) missing_duration: Option<&'a str>,
    pub(crate) easing: &'a str,
}

pub(crate) struct ThemeTiming {
    pub(crate) duration_ms: f64,
    pub(crate) easing: String,
}

/// Resolve calc(), variable references and browser-supported easing in the motion's scope.
pub(crate) fn read_theme_timing_tokens(
    element: &Element,
    duration_token: &str,
    easing_token: &str,
    fallback: Option<TimingFallback<'_>>,
) -> ThemeTiming {
    let read = || -> Option<ThemeTiming> {
        let document = element.owner_document()?;
        let view = document.default_view()?;
        let style = view.get_computed_style(element).ok().flatten()?;
        let duration = style.get_property_value(duration_token).ok()?;
        let easing = style.get_property_value(easing_token).ok()?;
        let probe = document
            .create_element("span")
            .ok()?
            .dyn_into::<HtmlElement>()
            .ok()?;
        let inline = probe.style();
        let _ = inline.set_property_with_priority("display", "none", "important");
        let duration = if duration.trim().is_empty() {
            fallback.as_ref().map_or("410ms", |fallback| {
                fallback.missing_duration.unwrap_or(fallback.duration)
            })
        } else {
            duration.trim()
        };
        let easing = if easing.trim().is_empty() {
            fallback
                .as_ref()
                .map_or("cubic-bezier(0.24, 1, 0.4, 1)", |fallback| fallback.easing)
        } else {
            easing.trim()
        };
        if let Some(fallback) = &fallback {
            let _ = inline.set_property_with_priority(
                "transition-duration",
                fallback.duration,
                "important",
            );
            let _ = inline.set_property_with_priority(
                "transition-timing-function",
                fallback.easing,
                "important",
            );
        }
        let _ = inline.set_property_with_priority("transition-duration", duration, "important");
        let _ =
            inline.set_property_with_priority("transition-timing-function", easing, "important");
        element.append_child(&probe).ok()?;
        // Computed styles are live. Read their values before detaching the probe.
        let resolved = view
            .get_computed_style(&probe)
            .ok()
            .flatten()
            .map(|resolved| ThemeTiming {
                duration_ms: time_ms(
                    &resolved
                        .get_property_value("transition-duration")
                        .unwrap_or_default(),
                )
                .unwrap_or_else(|| {
                    fallback
                        .as_ref()
                        .map_or(0.0, |fallback| fallback.milliseconds)
                }),
                easing: resolved
                    .get_property_value("transition-timing-function")
                    .unwrap_or_default(),
            });
        probe.remove();
        resolved
    };
    read().unwrap_or_else(|| ThemeTiming {
        duration_ms: 0.0,
        easing: String::from("linear"),
    })
}

fn time_ms(text: &str) -> Option<f64> {
    let (value, scale) = text
        .strip_suffix("ms")
        .map(|value| (value, 1.0))
        .or_else(|| text.strip_suffix('s').map(|value| (value, 1000.0)))?;
    let duration = value.parse::<f64>().ok()? * scale;
    (duration.is_finite() && duration >= 0.0).then_some(duration)
}
