use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};

use astryx_dioxus::{
    DateInput, DateInputPresentation, InternationalizationProvider,
    InternationalizationProviderProps, MessagesByLocale, Pagination, SegmentedControl,
    SegmentedControlItem, VStack,
};

#[path = "../../src/i18n/locales/fr_fr.rs"]
mod fr_fr;

use self::fr_fr::FR_FR;

#[component]
pub(super) fn InternationalizationProviderExamples() -> Element {
    rsx! {
        section { id: "internationalization-examples",
            h2 { "InternationalizationProvider" }
            InternationalizationProvider01ShippedLocale {}
            InternationalizationProvider02Overrides {}
            InternationalizationProvider03RtlDirection {}
            LocalFallbackCatalog {}
            UseDirectionHookUsage {}
        }
    }
}

#[component]
fn InternationalizationProvider01ShippedLocale() -> Element {
    let mut locale = use_signal(|| "en".to_owned());
    let mut value = use_signal(|| None::<String>);
    let messages = use_hook(|| {
        MessagesByLocale::from([(
            "fr-FR".to_owned(),
            FR_FR
                .iter()
                .map(|&(key, text)| (key.to_owned(), text.to_owned()))
                .collect(),
        )])
    });
    rsx! {
        div { id: "i18n-shipped-locale",
            h3 { "Load a shipped Astryx locale catalog" }
            SegmentedControl { label: "Language", value: locale(), on_change: move |next| locale.set(next),
                SegmentedControlItem { value: "en", label: "EN" }
                SegmentedControlItem { value: "fr-FR", label: "FR" }
            }
            div { lang: locale(),
                InternationalizationProvider { locale: locale(), messages,
                    DateInput { label: "Start date", presentation: DateInputPresentation::Popover,
                        value: value(), on_change: move |next| value.set(next) }
                }
            }
        }
    }
}

#[component]
fn InternationalizationProvider02Overrides() -> Element {
    let mut locale = use_signal(|| "en".to_owned());
    let mut value = use_signal(|| None::<String>);
    let overrides = MessagesByLocale::from([(
        "en".into(),
        [(
            "@astryx.dateInput.placeholder".into(),
            "Choose a date…".into(),
        )]
        .into(),
    )]);
    rsx! {
        div { id: "i18n-overrides",
            h3 { "Override one Astryx string" }
            SegmentedControl { label: "Override locale", value: locale(), on_change: move |next| locale.set(next),
                SegmentedControlItem { value: "en", label: "EN" }
                SegmentedControlItem { value: "pt-BR", label: "PT" }
            }
            InternationalizationProvider { locale: locale(), overrides,
                DateInput { label: "Start date", presentation: DateInputPresentation::Popover,
                    value: value(), on_change: move |next| value.set(next) }
            }
        }
    }
}

#[component]
fn InternationalizationProvider03RtlDirection() -> Element {
    let mut locale = use_signal(|| "en".to_owned());
    let mut page = use_signal(|| 3);
    let dir = InternationalizationProviderProps::get_locale_direction(&locale());
    rsx! {
        div { id: "i18n-rtl-direction",
            h3 { "Mirror the layout for right-to-left text" }
            InternationalizationProvider { locale: locale(), dir: Some(dir),
                VStack { lang: locale(), dir: dir.as_str(),
                    SegmentedControl { label: "Direction", value: locale(), on_change: move |next| locale.set(next),
                        SegmentedControlItem { value: "en", label: "LTR" }
                        SegmentedControlItem { value: "ar-SA", label: "RTL" }
                    }
                    Pagination { page: page(), total_pages: 20, on_change: move |next| page.set(next) }
                }
            }
        }
    }
}

#[component]
fn LocalFallbackCatalog() -> Element {
    let mut is_portuguese = use_signal(|| true);
    let mut page = use_signal(|| 2);
    let locale = if is_portuguese() { "pt-BR" } else { "en" };
    let messages = MessagesByLocale::from([(
        "pt".into(),
        [
            (
                "@astryx.pagination.previous".into(),
                "Página anterior".into(),
            ),
            ("@astryx.pagination.next".into(), "Próxima página".into()),
        ]
        .into(),
    )]);
    rsx! {
        div { id: "i18n-local-catalog",
            h3 { "Provide a local fallback catalog" }
            button { r#type: "button", onclick: move |_| is_portuguese.toggle(), "Change preview language" }
            div { lang: locale,
                InternationalizationProvider { locale, messages,
                    Pagination { page: page(), total_pages: 3, on_change: move |value| page.set(value),
                        label: if is_portuguese() { "Paginação" } else { "Pagination" },
                    }
                }
            }
        }
    }
}

#[component]
fn UseDirectionHookUsage() -> Element {
    let mut locale = use_signal(|| "en".to_owned());
    let dir = InternationalizationProviderProps::get_locale_direction(&locale());
    rsx! {
        div { id: "i18n-direction-hook",
            h3 { "useDirection — Hook Usage" }
            InternationalizationProvider { locale: locale(),
                VStack { lang: locale(), dir: dir.as_str(),
                    SegmentedControl { label: "Sparkline locale", value: locale(), on_change: move |next| locale.set(next),
                        SegmentedControlItem { value: "en", label: "English (LTR)" }
                        SegmentedControlItem { value: "ar", label: "العربية (RTL)" }
                    }
                    Sparkline {}
                }
            }
        }
    }
}

#[component]
fn Sparkline() -> Element {
    let direction = InternationalizationProviderProps::use_direction().as_str();
    // A direction change updates the existing canvas; it does not mount it again.
    use_effect(use_reactive!(|direction| draw_sparkline(direction)));
    rsx! {
        canvas { id: "i18n-sparkline-canvas", width: "200", height: "60",
            role: "img", "aria-label": "Sparkline rising from 10 to 75", "data-direction": direction,
        }
    }
}

// Narrow bindings for the demo's native canvas operations without extra web-sys features.
#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = HTMLCanvasElement)]
    type SparklineCanvas;
    #[wasm_bindgen(js_name = CanvasRenderingContext2D)]
    type SparklineContext;

    #[wasm_bindgen(method, structural, getter)]
    fn width(this: &SparklineCanvas) -> u32;
    #[wasm_bindgen(method, structural, getter)]
    fn height(this: &SparklineCanvas) -> u32;
    #[wasm_bindgen(method, structural, catch, js_name = getContext)]
    fn get_context(this: &SparklineCanvas, kind: &str)
    -> Result<Option<SparklineContext>, JsValue>;
    #[wasm_bindgen(method, structural, js_name = clearRect)]
    fn clear_rect(this: &SparklineContext, x: f64, y: f64, width: f64, height: f64);
    #[wasm_bindgen(method, structural, js_name = beginPath)]
    fn begin_path(this: &SparklineContext);
    #[wasm_bindgen(method, structural, setter, js_name = strokeStyle)]
    fn set_stroke_style(this: &SparklineContext, color: &str);
    #[wasm_bindgen(method, structural, setter, js_name = fillStyle)]
    fn set_fill_style(this: &SparklineContext, color: &str);
    #[wasm_bindgen(method, structural, setter, js_name = lineWidth)]
    fn set_line_width(this: &SparklineContext, width: f64);
    #[wasm_bindgen(method, structural, js_name = moveTo)]
    fn move_to(this: &SparklineContext, x: f64, y: f64);
    #[wasm_bindgen(method, structural, js_name = lineTo)]
    fn line_to(this: &SparklineContext, x: f64, y: f64);
    #[wasm_bindgen(method, structural)]
    fn stroke(this: &SparklineContext);
    #[wasm_bindgen(method, structural)]
    fn arc(this: &SparklineContext, x: f64, y: f64, radius: f64, start: f64, end: f64);
    #[wasm_bindgen(method, structural)]
    fn fill(this: &SparklineContext);
}

#[cfg(target_arch = "wasm32")]
fn draw_sparkline(direction: &str) {
    const VALUES: [f64; 8] = [10.0, 25.0, 18.0, 40.0, 32.0, 60.0, 48.0, 75.0];

    let Some(element) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.get_element_by_id("i18n-sparkline-canvas"))
        .filter(|element| element.local_name() == "canvas")
    else {
        return;
    };
    let canvas: &SparklineCanvas = element.unchecked_ref();
    let Ok(Some(ctx)) = canvas.get_context("2d") else {
        return;
    };
    let width = f64::from(canvas.width());
    let height = f64::from(canvas.height());
    let is_rtl = direction == "rtl";
    let mut points = VALUES.iter().enumerate().map(|(index, value)| {
        let progress = index as f64 / (VALUES.len() - 1) as f64;
        let progress = if is_rtl { 1.0 - progress } else { progress };
        let x = 4.0 + progress * (width - 8.0);
        let y = height - 5.0 - ((value - 10.0) / 65.0) * (height - 10.0);
        (x, y)
    });
    let Some(first) = points.next() else {
        return;
    };

    ctx.clear_rect(0.0, 0.0, width, height);
    ctx.begin_path();
    ctx.set_fill_style("#0064e0");
    ctx.set_stroke_style("#0064e0");
    ctx.set_line_width(2.0);
    ctx.move_to(first.0, first.1);
    let mut end = first;
    for (x, y) in points {
        ctx.line_to(x, y);
        end = (x, y);
    }
    ctx.stroke();
    ctx.begin_path();
    ctx.arc(end.0, end.1, 4.0, 0.0, std::f64::consts::TAU);
    ctx.fill();
}

#[cfg(not(target_arch = "wasm32"))]
fn draw_sparkline(_: &str) {}
