use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue, closure::Closure, prelude::wasm_bindgen};
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::{Object, Reflect};
#[cfg(target_arch = "wasm32")]
use web_sys::{FocusOptions, HtmlElement, Window};

use astryx_dioxus::{
    Button, ButtonVariant, HStack, SizeValue, SpacingStep, StackCrossAlignment, Switch, Token,
    VStack, use_scroll_overflow,
};

const FILTERS: [&str; 7] = [
    "Open now",
    "Free delivery",
    "Vegetarian",
    "Under $15",
    "Top rated",
    "Outdoor seating",
    "Pet friendly",
];
const STRIP_ID: &str = "scroll-overflow-filter-strip";
const FADE_FROM_LEFT: &str = "linear-gradient(to right, transparent, black var(--spacing-8))";
const FADE_FROM_RIGHT: &str = "linear-gradient(to left, transparent, black var(--spacing-8))";
const FADE_BOTH: &str = "linear-gradient(to right, transparent, black var(--spacing-8), black calc(100% - var(--spacing-8)), transparent)";

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = HTMLElement)]
    type NativeScrollStrip;

    #[wasm_bindgen(method, structural, js_name = scrollBy)]
    fn scroll_by(this: &NativeScrollStrip, options: &Object);
    #[wasm_bindgen(method, structural, getter, js_name = scrollLeft)]
    fn scroll_left(this: &NativeScrollStrip) -> f64;
}

fn page_filters(step: i8) {
    #[cfg(target_arch = "wasm32")]
    if let Some(window) = web_sys::window()
        && let Some(strip) = window
            .document()
            .and_then(|document| document.get_element_by_id(STRIP_ID))
            .and_then(|element| element.dyn_into::<HtmlElement>().ok())
    {
        // The paging action previously resumed after the caller's click dispatch.
        let view = window.clone();
        let callback = Closure::once_into_js(move || {
            if strip.is_connected() {
                let _ = scroll_filters(&view, &strip, step);
            }
        });
        window.queue_microtask(callback.unchecked_ref());
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = step;
}

#[cfg(target_arch = "wasm32")]
fn scroll_filters(window: &Window, strip: &HtmlElement, step: i8) -> Result<(), JsValue> {
    let Some(style) = window.get_computed_style(strip)? else {
        return Ok(());
    };
    let sign = if style.get_property_value("direction")? == "rtl" {
        -1.0
    } else {
        1.0
    };
    let client_width = f64::from(strip.client_width());
    let options = Object::new();
    Reflect::set(
        &options,
        &"left".into(),
        &(sign * f64::from(step) * client_width * 0.8).into(),
    )?;
    Reflect::set(&options, &"behavior".into(), &"instant".into())?;
    let native: &NativeScrollStrip = strip.unchecked_ref();
    native.scroll_by(&options);

    let offset = sign * native.scroll_left();
    let remaining = f64::from(strip.scroll_width()) - client_width - offset;
    // Keep keyboard focus in the pattern when the activated button disappears.
    if (step < 0 && offset <= 1.0) || (step >= 0 && remaining <= 1.0) {
        let focus = FocusOptions::new();
        focus.set_prevent_scroll(true);
        strip.focus_with_options(&focus)?;
    }
    Ok(())
}

#[component]
pub(super) fn UseScrollOverflowExamples() -> Element {
    let mut filters = use_signal(|| FILTERS[..2].to_vec());
    let mut is_rtl = use_signal(|| false);
    let overflow = use_scroll_overflow();
    let next_filter = FILTERS
        .into_iter()
        .find(|filter| !filters.read().contains(filter));
    let (fade_start, fade_end) = if is_rtl() {
        (FADE_FROM_RIGHT, FADE_FROM_LEFT)
    } else {
        (FADE_FROM_LEFT, FADE_FROM_RIGHT)
    };
    let mask = match (overflow.overflow_start, overflow.overflow_end) {
        (true, true) => FADE_BOTH,
        (true, false) => fade_start,
        (false, true) => fade_end,
        (false, false) => "none",
    };

    rsx! {
        section { id: "use-scroll-overflow-examples",
            h2 { "useScrollOverflow — Filter Strip Edge Fades" }
            VStack { gap: SpacingStep::Three, width: SizeValue::from(320), max_width: SizeValue::from("100%"),
                div { id: STRIP_ID, role: "group", aria_label: "Active filters",
                    dir: if is_rtl() { "rtl" } else { "ltr" },
                    tabindex: if overflow.has_overflow { 0 } else { -1 },
                    onmounted: overflow.scroll_ref,
                    style: "display:flex;gap:var(--spacing-2);overflow-x:auto;mask-image:{mask}",
                    for filter in filters() {
                        Token { key: "{filter}", label: filter, style: "flex-shrink:0",
                            on_remove: move |_| filters.write().retain(|item| *item != filter),
                        }
                    }
                }
                HStack { gap: SpacingStep::Three, v_align: StackCrossAlignment::Center,
                    Button { id: "scroll-overflow-add-filter", label: "Add filter", variant: ButtonVariant::Secondary,
                        is_disabled: next_filter.is_none(), onclick: move |_| {
                            if let Some(filter) = next_filter {
                                filters.write().push(filter);
                            }
                        },
                    }
                    Switch { id: "scroll-overflow-rtl", label: "Right to left", value: is_rtl(),
                        on_change: move |value| is_rtl.set(value),
                    }
                }
                if overflow.has_overflow {
                    HStack { gap: SpacingStep::Two,
                        if overflow.overflow_start {
                            Button { id: "scroll-overflow-previous", label: "Previous filters",
                                variant: ButtonVariant::Secondary, aria_controls: STRIP_ID,
                                onclick: move |_| page_filters(-1),
                            }
                        }
                        if overflow.overflow_end {
                            Button { id: "scroll-overflow-next", label: "Next filters",
                                variant: ButtonVariant::Secondary, aria_controls: STRIP_ID,
                                onclick: move |_| page_filters(1),
                            }
                        }
                    }
                }
            }
        }
    }
}
