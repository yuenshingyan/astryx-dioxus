use dioxus::prelude::*;

use astryx_dioxus::{
    CheckboxIndicator, CheckboxIndicatorState, MergedRef, MountedRef, RadioIndicator,
    RadioIndicatorState, UseIndicatorFocusRingOptions, use_indicator_focus_ring, use_merged_refs,
};

#[derive(Clone, Copy, PartialEq)]
enum Selection {
    Checkbox(Signal<bool>),
    Radio {
        selected: Signal<usize>,
        value: usize,
    },
}

impl Selection {
    fn is_checked(self) -> bool {
        match self {
            Self::Checkbox(value) => value(),
            Self::Radio { selected, value } => selected() == value,
        }
    }

    fn input_type(self) -> &'static str {
        match self {
            Self::Checkbox(_) => "checkbox",
            Self::Radio { .. } => "radio",
        }
    }

    fn change(self, is_checked: bool) {
        match self {
            Self::Checkbox(mut value) => value.set(is_checked),
            Self::Radio {
                mut selected,
                value,
            } if is_checked => selected.set(value),
            Self::Radio { .. } => (),
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Artwork {
    BuiltIn,
    Replacement,
    Empty,
    Svg,
}

// This replacement accepts no ring prop. The owner still paints its own element.
#[component]
fn ReplacementIndicator(class: String, is_checked: bool) -> Element {
    rsx! {
        span { class, "aria-hidden": "true",
            style: "display:inline-flex;align-items:center;justify-content:center;width:20px;height:20px;border-radius:50%;border:1px solid currentColor",
            if is_checked { "✓" }
        }
    }
}

#[component]
fn FocusControl(
    id: &'static str,
    label: &'static str,
    selection: Selection,
    #[props(default = Artwork::BuiltIn)] artwork: Artwork,
    #[props(default)] should_skip_ring: bool,
    #[props(default)] is_input_disabled: bool,
    #[props(default = true)] has_bound_ref: bool,
) -> Element {
    let indicator_ref = use_hook(MountedRef::default);
    let merged = use_merged_refs([
        Some(MergedRef::Object(indicator_ref.clone())),
        None,
        None,
        None,
        None,
        None,
    ]);
    let ring = use_indicator_focus_ring(
        indicator_ref,
        if should_skip_ring {
            UseIndicatorFocusRingOptions { is_disabled: true }
        } else {
            UseIndicatorFocusRingOptions::default()
        },
    );
    let mut focus_count = use_signal(|| 0_usize);
    let picture_class = format!("ring-picture-generation-{}", focus_count() % 2);
    let picture = match artwork {
        Artwork::BuiltIn => match selection {
            Selection::Checkbox(_) => rsx! {
                CheckboxIndicator { state: if selection.is_checked() { CheckboxIndicatorState::Checked } else { CheckboxIndicatorState::Unchecked }, class: picture_class }
            },
            Selection::Radio { .. } => rsx! {
                RadioIndicator { state: if selection.is_checked() { RadioIndicatorState::Checked } else { RadioIndicatorState::Unchecked }, class: picture_class }
            },
        },
        Artwork::Replacement => {
            rsx! { ReplacementIndicator { class: picture_class, is_checked: selection.is_checked() } }
        }
        Artwork::Empty => rsx! {},
        Artwork::Svg => {
            rsx! { svg { width: 20, height: 20, "aria-hidden": "true", circle { cx: 10, cy: 10, r: 8 } } }
        }
    };
    rsx! {
        label { id: "{id}-owner", r#for: "{id}-input", "data-focus-count": focus_count(),
            style: "display:inline-flex;position:relative;align-items:center;gap:8px;padding:8px;margin:4px",
            onfocusin: move |event| { ring.focus_props.on_focus.call(event); focus_count += 1; },
            onfocusout: ring.focus_props.on_blur,
            input { id: "{id}-input", r#type: selection.input_type(), name: "ring-demo-radio",
                style: "position:absolute;width:1px;height:1px;opacity:0;clip-path:inset(50%)",
                checked: selection.is_checked(), disabled: is_input_disabled,
                onchange: move |event| selection.change(event.checked()),
            }
            span { id: "{id}-container", "aria-hidden": "true", style: "display:inline-flex",
                onmounted: move |event| { if has_bound_ref { merged(event); } },
                {picture}
            }
            span { "{label}" }
        }
    }
}

#[component]
fn Controls(has_diagnostics: bool, should_skip_probe: bool) -> Element {
    let checkbox = use_signal(|| false);
    let replacement = use_signal(|| false);
    let disabled = use_signal(|| false);
    let radio = use_signal(|| 0_usize);
    let guard = use_signal(|| false);
    let missing = use_signal(|| false);
    let empty = use_signal(|| false);
    let svg = use_signal(|| false);
    rsx! {
        div { id: "ring-controls",
            button { id: "ring-before", r#type: "button", "Before controls" }
            FocusControl { id: "ring-checkbox", label: "Receive updates", selection: Selection::Checkbox(checkbox) }
            fieldset { style: "display:inline-block", legend { "Delivery" }
                FocusControl { id: "ring-radio-a", label: "Email", selection: Selection::Radio { selected: radio, value: 0 } }
                FocusControl { id: "ring-radio-b", label: "Message", selection: Selection::Radio { selected: radio, value: 1 } }
            }
            FocusControl { id: "ring-replacement", label: "Custom indicator with no ring prop", selection: Selection::Checkbox(replacement), artwork: Artwork::Replacement }
            FocusControl { id: "ring-disabled", label: "Disabled control", selection: Selection::Checkbox(disabled), should_skip_ring: true, is_input_disabled: true }
            if has_diagnostics {
                p { "Boundary probes below are diagnostic fixtures, not recommended control patterns. The guard input intentionally stays focusable to test the hook independently of native disabling." }
                FocusControl { id: "ring-guard", label: "Diagnostic ring guard", selection: Selection::Checkbox(guard), should_skip_ring: should_skip_probe }
                FocusControl { id: "ring-missing", label: "Diagnostic missing ref", selection: Selection::Checkbox(missing), has_bound_ref: false }
                FocusControl { id: "ring-empty", label: "Diagnostic empty wrapper", selection: Selection::Checkbox(empty), artwork: Artwork::Empty }
                FocusControl { id: "ring-svg", label: "Diagnostic non-HTML child", selection: Selection::Checkbox(svg), artwork: Artwork::Svg }
            }
            button { id: "ring-after", r#type: "button", "After controls" }
        }
    }
}

#[component]
pub(super) fn UseIndicatorFocusRingExamples(#[props(default)] has_diagnostics: bool) -> Element {
    let mut is_mounted = use_signal(|| true);
    let mut should_skip_probe = use_signal(|| true);
    rsx! {
        section { id: "use-indicator-focus-ring-examples",
            h2 { "useIndicatorFocusRing" }
            p { "Tab into the controls to outline each indicator. Pointer entry stays quiet. The indicator's own border radius shapes the ring." }
            if has_diagnostics {
                button { id: "ring-toggle-mount", r#type: "button", onclick: move |_| is_mounted.toggle(), "Mount or remove controls" }
                button { id: "ring-toggle-guard", r#type: "button", onclick: move |_| should_skip_probe.toggle(), "Toggle diagnostic ring guard" }
            }
            if is_mounted() { Controls { has_diagnostics, should_skip_probe: should_skip_probe() } }
        }
    }
}
