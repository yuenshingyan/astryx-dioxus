//! Measured on-media text contrast for the published Toast pattern.

use std::iter::successors;

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, Object, Reflect};
use web_sys::{Element, HtmlElement, MediaQueryList, Window};

const MEDIA_ATTRIBUTE: &str = "data-astryx-media";

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = MutationObserver)]
    type MutationObserver;

    #[wasm_bindgen(constructor, catch)]
    fn new(callback: &Function) -> Result<MutationObserver, JsValue>;

    #[wasm_bindgen(method, structural, catch)]
    fn observe(this: &MutationObserver, target: &Element, options: &Object) -> Result<(), JsValue>;

    #[wasm_bindgen(method, structural)]
    fn disconnect(this: &MutationObserver);
}

/// Resample on inherited theme mutations and system color preference changes.
pub(crate) struct PatternMedia {
    observer: Ancestors,
    preference: MediaQueryList,
}

impl PatternMedia {
    /// Apply the first measurement immediately and own any subsequent resampling.
    pub(crate) fn watch(view: &Window, card: &HtmlElement, media: &Element) -> Option<Self> {
        sample(view, card, media);
        let callback = {
            let (view, card, media) = (view.clone(), card.clone(), media.clone());
            Closure::own_aborting(move || sample(&view, &card, &media))
        };
        let observer = Ancestors {
            native: MutationObserver::new(callback.as_js_value().unchecked_ref()).ok()?,
            callback,
        };
        let options = Object::new();
        let filter: Array = ["class", "style", "data-theme", "data-astryx-theme"]
            .into_iter()
            .map(JsValue::from_str)
            .collect();
        Reflect::set(&options, &"attributes".into(), &true.into()).ok()?;
        Reflect::set(&options, &"attributeFilter".into(), &filter).ok()?;
        for ancestor in successors(card.parent_element(), |element| element.parent_element()) {
            observer.native.observe(&ancestor, &options).ok()?;
        }
        let preference = view.match_media("(prefers-color-scheme: dark)").ok()??;
        preference
            .add_event_listener_with_callback("change", observer.function())
            .ok()?;
        Some(Self {
            observer,
            preference,
        })
    }
}

impl Drop for PatternMedia {
    fn drop(&mut self) {
        let _ = self
            .preference
            .remove_event_listener_with_callback("change", self.observer.function());
    }
}

struct Ancestors {
    native: MutationObserver,
    callback: Closure<dyn Fn()>,
}

impl Ancestors {
    fn function(&self) -> &Function {
        self.callback.as_js_value().unchecked_ref()
    }
}

impl Drop for Ancestors {
    fn drop(&mut self) {
        self.native.disconnect();
    }
}

fn sample(view: &Window, card: &HtmlElement, media: &Element) {
    let _ = media.remove_attribute(MEDIA_ATTRIBUTE);
    let Some(background) = computed(view, card, "background-color") else {
        return;
    };
    let mut channels = channels(&background);
    let surface = next_rgb(&mut channels);
    let alpha = channels.next();
    let dark = resolve(view, card, "var(--color-on-dark)");
    let light = resolve(view, card, "var(--color-on-light)");
    let ambient = resolve(view, card, "inherit");
    if alpha.is_some_and(|alpha| alpha < 1.0) {
        return;
    }
    if let (Some(surface), Some(dark), Some(light), Some(ambient)) = (surface, dark, light, ambient)
    {
        let surface = luminance(surface);
        let dark_ratio = contrast(surface, luminance(dark));
        let light_ratio = contrast(surface, luminance(light));
        if contrast(surface, luminance(ambient)) >= dark_ratio.max(light_ratio) {
            return;
        }
        let selected = if dark_ratio > light_ratio {
            "dark"
        } else {
            "light"
        };
        let _ = media.set_attribute(MEDIA_ATTRIBUTE, selected);
    }
}

fn computed(view: &Window, element: &Element, property: &str) -> Option<String> {
    view.get_computed_style(element)
        .ok()??
        .get_property_value(property)
        .ok()
}

fn resolve(view: &Window, card: &HtmlElement, value: &str) -> Option<[f64; 3]> {
    let probe: HtmlElement = card
        .owner_document()?
        .create_element("span")
        .ok()?
        .dyn_into()
        .ok()?;
    probe.style().set_property("color", value).ok()?;
    card.append_child(&probe).ok()?;
    let color = computed(view, &probe, "color");
    probe.remove();
    next_rgb(&mut channels(&color?))
}

fn channels(color: &str) -> impl Iterator<Item = f64> + '_ {
    color
        .split(|ch: char| !ch.is_ascii_digit() && ch != '.')
        .filter(|value| !value.is_empty())
        .map(|value| value.parse().unwrap_or(f64::NAN))
}

fn next_rgb(channels: &mut impl Iterator<Item = f64>) -> Option<[f64; 3]> {
    Some([channels.next()?, channels.next()?, channels.next()?])
}

fn luminance(rgb: [f64; 3]) -> f64 {
    rgb.into_iter()
        .zip([0.2126, 0.7152, 0.0722])
        .map(|(sample, weight)| {
            let channel = sample / 255.0;
            let linear = if channel <= 0.04045 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            };
            linear * weight
        })
        .sum()
}

fn contrast(a: f64, b: f64) -> f64 {
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}
