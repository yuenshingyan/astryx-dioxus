use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use super::bottom_sheet_switcher_context::BottomSheetSwitcherContext;
use crate::layout::padding::spacing_step_css;
use crate::{DialogPurpose, LayerContentBoundary, SizeValue, SpacingStep};

/// Height budget for a bottom sheet.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum BottomSheetHeight {
    /// Fit the content up to the tall viewport limit.
    Hug,
    /// Fill the shorter default viewport budget.
    #[default]
    Capped,
    /// Fill the tall viewport budget.
    Tall,
    /// Use the supplied CSS size as the height budget.
    Custom(SizeValue),
}

/// An extra visible height at which the sheet can rest after a drag.
#[derive(Clone, Debug, PartialEq)]
pub enum BottomSheetSnapPoint {
    /// Fraction of the layout viewport, in `(0, 1]`.
    Fraction(f64),
    /// A positive pixel or percentage length, such as `96px` or `50%`.
    Length(String),
}

impl From<f64> for BottomSheetSnapPoint {
    fn from(value: f64) -> Self {
        Self::Fraction(value)
    }
}

impl From<&str> for BottomSheetSnapPoint {
    fn from(value: &str) -> Self {
        Self::Length(value.to_owned())
    }
}

impl BottomSheetSnapPoint {
    fn as_css(&self) -> Option<String> {
        match self {
            Self::Fraction(value) if *value > 0.0 && *value <= 1.0 => {
                Some(format!("{}%", value * 100.0))
            }
            Self::Length(value) => {
                let value = value.trim();
                let normalized = value.to_ascii_lowercase();
                let number = normalized
                    .strip_suffix("px")
                    .or_else(|| normalized.strip_suffix('%'))?;
                let is_digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
                let is_decimal = match number.split_once('.') {
                    Some((whole, fraction)) => {
                        is_digits(whole) && !fraction.is_empty() && is_digits(fraction)
                    }
                    None => !number.is_empty() && is_digits(number),
                };
                let amount = number.parse::<f64>().ok()?;
                (is_decimal && amount.is_finite() && amount > 0.0).then_some(normalized)
            }
            Self::Fraction(_) => None,
        }
    }
}

/// A caller-controlled sheet anchored to the bottom of the viewport.
#[component]
pub fn BottomSheet(
    #[props(default)] is_open: bool,
    #[props(default)] on_open_change: EventHandler<bool>,
    label: String,
    children: Element,
    #[props(default)] height: BottomSheetHeight,
    #[props(default)] purpose: DialogPurpose,
    #[props(default)] padding: Option<SpacingStep>,
    /// Identifies a child step within the deprecated BottomSheetSwitcher.
    #[props(default)]
    sheet_id: Option<String>,
    /// DOM ID of the element to focus on final close, resolved when the sheet closes.
    #[props(default)]
    final_focus_ref: Option<String>,
    /// Extra drag detents below the sheet's fully expanded height.
    #[props(default)]
    snap_points: Vec<BottomSheetSnapPoint>,
    /// Whether to present as a native modal with a scrim and scroll lock.
    #[props(default = true)]
    has_scrim: bool,
) -> Element {
    let step = sheet_id.filter(|id| !id.trim().is_empty());
    let switcher = step
        .as_ref()
        .and_then(|_| try_consume_context::<Signal<BottomSheetSwitcherContext>>());
    let mut has_mounted = use_signal(|| false);
    let was_initially_requested = use_hook(|| is_open);
    let is_open = match switcher {
        Some(state) => state.read().active_sheet == step,
        None => is_open && has_mounted(),
    };
    let request_close = use_callback(move |()| {
        if let Some(state) = switcher {
            let callback = {
                let current = state.peek();
                (current.active_sheet == step).then_some(current.on_active_sheet_change)
            };
            if let Some(callback) = callback {
                callback.call(None);
            }
        } else {
            on_open_change.call(false);
        }
    });
    let (height_name, budget) = match height {
        BottomSheetHeight::Hug => ("hug", "92dvh".to_owned()),
        BottomSheetHeight::Capped => ("capped", "62dvh".to_owned()),
        BottomSheetHeight::Tall => ("tall", "92dvh".to_owned()),
        BottomSheetHeight::Custom(height) => ("custom", height.as_css()?),
    };
    let padding = padding.map_or(
        "var(--astryx-bottom-sheet-padding, var(--spacing-4))",
        spacing_step_css,
    );
    let style = format!("--_sheet-budget:{budget};--_sheet-padding:{padding}");
    let points = snap_points
        .iter()
        .filter_map(BottomSheetSnapPoint::as_css)
        .collect::<Vec<_>>()
        .join(" ");
    let body_label = label.clone();
    let role = if purpose == DialogPurpose::Required {
        "alertdialog"
    } else {
        "dialog"
    };
    let purpose = match purpose {
        DialogPurpose::Info => "info",
        DialogPurpose::Form => "form",
        DialogPurpose::Required => "required",
    };
    let owner = use_hook(|| format!("astryx-bottom-sheet-{}", current_scope_id().0));
    let mount_owner = owner.clone();
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    rsx! {
        dialog {
            class: "astryx-bottom-sheet",
            role,
            "aria-label": label,
            "data-astryx-sheet": owner,
            "data-open": is_open.to_string(),
            "data-height": height_name,
            "data-purpose": purpose,
            "data-scrim": (has_scrim || switcher.is_some()).to_string(),
            "data-switcher": switcher.is_some().to_string(),
            "data-snap-points": points,
            "data-final-focus": final_focus_ref,
            style,
            onclick: move |event| event.stop_propagation(),
            onmounted: move |_| {
                if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                let mut eval = document::eval(concat!(
                    include_str!("sheet_gestures.js"), "\n",
                    include_str!("panel.js"), "\n",
                    include_str!("stack.js"), "\n",
                    include_str!("host.js"),
                ));
                let _ = eval.send((mount_owner.clone(), was_initially_requested));
                controller.set(Some(eval));
                has_mounted.set(true);
                spawn(async move {
                    while eval.recv::<bool>().await.is_ok() { request_close.call(()); }
                });
            },
            div { class: "astryx-bottom-sheet__panel", tabindex: -1,
                div { class: "astryx-bottom-sheet__handle", "aria-hidden": "true" }
                div { class: "astryx-bottom-sheet__body", role: "region", "aria-label": body_label, tabindex: -1,
                    div { class: "astryx-bottom-sheet__content",
                        LayerContentBoundary { {children} }
                    }
                }
            }
        }
    }
}
