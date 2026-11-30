use dioxus::prelude::*;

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
    rsx! {
        canvas { key: "{direction}", id: "i18n-sparkline-canvas", width: "200", height: "60",
            role: "img", "aria-label": "Sparkline rising from 10 to 75", "data-direction": direction,
            onmounted: move |_| {
                let _ = document::eval(r#"
                    const canvas = document.getElementById('i18n-sparkline-canvas');
                    const ctx = canvas?.getContext('2d');
                    if (!ctx) return;
                    const values = [10, 25, 18, 40, 32, 60, 48, 75];
                    const rtl = canvas.dataset.direction === 'rtl';
                    ctx.clearRect(0, 0, canvas.width, canvas.height);
                    ctx.beginPath();
                    ctx.strokeStyle = ctx.fillStyle = '#0064e0';
                    ctx.lineWidth = 2;
                    let x, y;
                    for (const [index, value] of values.entries()) {
                        const progress = index / (values.length - 1);
                        x = 4 + (rtl ? 1 - progress : progress) * (canvas.width - 8);
                        y = canvas.height - 5 - ((value - 10) / 65) * (canvas.height - 10);
                        if (index === 0) ctx.moveTo(x, y);
                        else ctx.lineTo(x, y);
                    }
                    ctx.stroke();
                    ctx.beginPath();
                    ctx.arc(x, y, 4, 0, Math.PI * 2);
                    ctx.fill();
                "#);
            },
        }
    }
}
