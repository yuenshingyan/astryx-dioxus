use std::sync::atomic::{AtomicUsize, Ordering};

use dioxus::core::AttributeValue;
use dioxus::prelude::*;

use super::dialog_context::DialogContext;
use super::dialog_dismissal::use_dialog_dismissal;
use crate::layer::input_hold::ENTRANCE_INPUT_CONTROLLER;
use crate::layer::{layer_click_boundary, use_layer_depth};
use crate::layout::padding::spacing_step_css;
use crate::utils::input_stream::INPUT_STREAM_CONTROLLER;
use crate::{LayerContentBoundary, LayerDepthProvider, SizeValue, SizeValueError, SpacingStep};

/// Which automatic dismissal methods a dialog allows.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum DialogPurpose {
    /// Escape and backdrop clicks request dismissal.
    #[default]
    Info,
    /// Escape requests dismissal; backdrop clicks cannot discard the form.
    Form,
    /// No implicit dismissal. The caller supplies explicit actions.
    Required,
}

/// Surface geometry of a dialog.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum DialogVariant {
    #[default]
    Standard,
    Fullscreen,
}

/// Static offsets for a standard modal. Omit the position to center the dialog.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DialogPosition {
    /// Logical inline-start offset, in pixels or as a CSS value.
    pub start: Option<SizeValue>,
    /// Logical inline-end offset, in pixels or as a CSS value.
    pub end: Option<SizeValue>,
    /// Logical block-start offset, in pixels or as a CSS value.
    pub top: Option<SizeValue>,
    /// Logical block-end offset, in pixels or as a CSS value.
    pub bottom: Option<SizeValue>,
}

impl DialogPosition {
    fn css(&self) -> Result<String, SizeValueError> {
        let mut css = String::from(";margin:0");
        for (property, value) in [
            ("inset-inline-start", &self.start),
            ("inset-inline-end", &self.end),
            ("inset-block-start", &self.top),
            ("inset-block-end", &self.bottom),
        ] {
            let value = match value {
                None => "auto".into(),
                // Unlike dimensions, offsets also accept finite negative pixels.
                Some(SizeValue::Pixels(px)) if px.is_finite() => format!("{px}px"),
                Some(value) => value.as_css()?,
            };
            css.push_str(&format!(";{property}:{value}"));
        }
        Ok(css)
    }
}

// Scope numbers can repeat in separate live VirtualDoms. This mount-stable,
// process-local namespace prevents their DOM owners and title IDs colliding;
// it is not an SSR/client hydration identifier protocol.
static NEXT_DIALOG_ID: AtomicUsize = AtomicUsize::new(1);

#[derive(Clone, Copy)]
pub(super) struct DialogFocusOwner;

#[derive(Clone, Copy)]
enum DialogNameMode {
    Automatic,
    Label,
    Reference,
}

impl DialogNameMode {
    fn as_str(self) -> &'static str {
        match self {
            Self::Automatic => "automatic",
            Self::Label => "label",
            Self::Reference => "reference",
        }
    }
}

/// A caller-controlled native modal dialog, or a nonmodal inline preview.
#[component]
pub fn Dialog(
    is_open: bool,
    on_open_change: EventHandler<bool>,
    children: Element,
    #[props(default)] purpose: DialogPurpose,
    #[props(default)] variant: DialogVariant,
    #[props(default)] is_inline: bool,
    /// Explicit accessible label. Omit it to use a rendered DialogHeader title.
    /// An explicit value, including an empty string, disables automatic naming.
    #[props(default)]
    label: Option<String>,
    /// Explicit title reference; takes precedence over both label and default title.
    #[props(default)]
    labelled_by: Option<String>,
    #[props(default)] width: Option<SizeValue>,
    #[props(default)] max_height: Option<SizeValue>,
    #[props(default)] padding: Option<SpacingStep>,
    /// Offsets for a standard modal; ignored for fullscreen and inline previews.
    #[props(default)]
    position: Option<DialogPosition>,
    #[props(default)] class: String,
    /// Additional root attributes and callbacks. Caller press handlers run before
    /// the modal's framework-only boundary; inline preview handlers still bubble.
    #[props(extends = GlobalAttributes)]
    attributes: Vec<Attribute>,
) -> Element {
    use_context_provider(|| DialogFocusOwner);
    let owner = use_hook(|| {
        format!(
            "astryx-dialog-{}",
            NEXT_DIALOG_ID.fetch_add(1, Ordering::Relaxed)
        )
    });
    let context_is_inline = use_memo(use_reactive((&is_inline,), |(is_inline,)| is_inline));
    use_context_provider(|| DialogContext {
        title_id: format!("{owner}-title"),
        is_inline: context_is_inline,
    });
    let name_mode = match (&labelled_by, &label) {
        (Some(_), _) => DialogNameMode::Reference,
        (_, Some(_)) => DialogNameMode::Label,
        _ => DialogNameMode::Automatic,
    };
    let mount_owner = owner.clone();
    let request_close = use_callback(move |()| on_open_change.call(false));
    let dismissal_mounted = use_dialog_dismissal(
        is_open,
        is_inline,
        purpose == DialogPurpose::Required,
        use_layer_depth(),
        request_close,
    );
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    use_effect(use_reactive((&is_inline,), move |(is_inline,)| {
        if is_inline && let Some(eval) = controller.take() {
            let _ = eval.send(());
        }
    }));
    let width = width
        .as_ref()
        .map(SizeValue::as_css)
        .transpose()?
        .unwrap_or_else(|| "400px".into());
    let max_height = max_height
        .as_ref()
        .map(SizeValue::as_css)
        .transpose()?
        .unwrap_or_else(|| "75dvh".into());
    let mut style = format!("--_dialog-width:{width};--_dialog-max-height:{max_height}");
    if let Some(padding) = padding {
        style.push_str(&format!(
            ";--_dialog-explicit-padding:{}",
            spacing_step_css(padding)
        ));
    }
    if !is_inline
        && variant == DialogVariant::Standard
        && let Some(position) = position
    {
        style.push_str(&position.css()?);
    }
    let variant = if variant == DialogVariant::Fullscreen {
        "fullscreen"
    } else {
        "standard"
    };
    // Layer defaults stop outer formatting without replacing theme or caller styles.
    let class =
        format!("astryx-dialog {class} astryx-layer-text-reset astryx-layer-structure-reset");
    let attributes: Vec<_> = attributes
        .into_iter()
        .filter(|attribute| {
            !matches!(
                attribute.name,
                "class"
                    | "style"
                    | "open"
                    | "hidden"
                    | "data-variant"
                    | "data-purpose"
                    | "data-open"
                    | "data-astryx-dialog-owner"
                    | "data-dialog-entering"
                    | "data-dialog-name-mode"
                    | "onmounted"
                    | "aria-labelledby"
                    | "aria-label"
            )
        })
        .map(|mut attribute| {
            // The approved behavior accepts callbacks, not native inline-script
            // attributes. Keep malformed onclick values inert in both modes.
            if attribute.name == "onclick"
                && !matches!(
                    &attribute.value,
                    AttributeValue::Listener(_) | AttributeValue::None
                )
            {
                attribute.value = AttributeValue::None;
            }
            attribute
        })
        .collect();
    let has_role = attributes.iter().any(|attribute| attribute.name == "role");
    if is_inline {
        return rsx! { div { class, "data-variant": variant, style, hidden: !is_open,
            "aria-label": label, "aria-labelledby": labelled_by, ..attributes,
            LayerDepthProvider { LayerContentBoundary { {children} } }
        } };
    }
    let boundary = layer_click_boundary(&attributes);
    // Dioxus can combine duplicate listener attributes rather than overwrite
    // them. Keep only the composed handler for each boundary event, so a caller
    // runs once. Unrelated caller attributes and inline behavior stay intact.
    let mut attributes = attributes;
    attributes.retain(|attribute| !boundary.iter().any(|owned| owned.name == attribute.name));
    attributes.extend(boundary);
    let role = (!has_role && purpose == DialogPurpose::Required).then_some("alertdialog");
    let purpose = match purpose {
        DialogPurpose::Info => "info",
        DialogPurpose::Form => "form",
        DialogPurpose::Required => "required",
    };
    rsx! {
        dialog { class, "data-variant": variant, "data-purpose": purpose, "data-open": is_open.to_string(),
            "data-astryx-dialog-owner": owner, "data-dialog-name-mode": name_mode.as_str(),
            style, role, "aria-label": label, "aria-labelledby": labelled_by,
            onmounted: move |event| {
                dismissal_mounted.call(event);
                if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                let mut eval = document::eval(&format!(
                    "{INPUT_STREAM_CONTROLLER}\n{ENTRANCE_INPUT_CONTROLLER}\n{}",
                    include_str!("dialog.js"),
                ));
                let _ = eval.send(mount_owner.clone());
                controller.set(Some(eval));
                spawn(async move {
                    while eval.recv::<bool>().await.is_ok() { request_close.call(()); }
                });
            },
            ..attributes,
            LayerDepthProvider { LayerContentBoundary { {children} } }
        }
    }
}

#[cfg(test)]
mod tests {
    use dioxus::prelude::*;
    use dioxus_ssr::render;

    use crate::{SizeValue, SizeValueError};

    use super::{Dialog, DialogPosition, DialogVariant};

    #[test]
    fn position_is_omitted_for_centering_and_ignored_for_inline_or_fullscreen() {
        for (is_inline, variant, has_position) in [
            (false, DialogVariant::Standard, false),
            (false, DialogVariant::Standard, true),
            (true, DialogVariant::Standard, true),
            (false, DialogVariant::Fullscreen, true),
        ] {
            let mut dom = VirtualDom::new_with_props(
                |(is_inline, variant, has_position): (bool, DialogVariant, bool)| {
                    let position = has_position.then(|| DialogPosition {
                        start: Some(SizeValue::from(24)),
                        end: Some(SizeValue::from("2rem")),
                        top: Some(SizeValue::from(-2)),
                        bottom: Some(SizeValue::from("10vh")),
                    });
                    rsx! {
                        Dialog { is_open: false, on_open_change: |_| {}, is_inline,
                            variant, position, "Position probe"
                        }
                    }
                },
                (is_inline, variant, has_position),
            );
            dom.rebuild_in_place();
            let html = render(&dom);
            let should_apply = has_position && !is_inline && variant == DialogVariant::Standard;
            assert_eq!(html.contains(";margin:0"), should_apply, "{html}");
            for offset in [
                "inset-inline-start:24px",
                "inset-inline-end:2rem",
                "inset-block-start:-2px",
                "inset-block-end:10vh",
            ] {
                assert_eq!(html.contains(offset), should_apply, "{html}");
            }
        }
    }

    #[test]
    fn offsets_preserve_logical_axes_and_accept_pixels_or_css() {
        let position = DialogPosition {
            start: Some(SizeValue::from(16)),
            end: Some(SizeValue::from("var(--edge)")),
            top: Some(SizeValue::from(-2)),
            bottom: None,
        };
        assert_eq!(
            position.css().expect("valid offsets"),
            ";margin:0;inset-inline-start:16px;inset-inline-end:var(--edge);inset-block-start:-2px;inset-block-end:auto"
        );
    }

    #[test]
    fn offsets_reject_nonfinite_pixels_and_unisolated_css() {
        for (offset, error) in [
            (SizeValue::Pixels(f64::NAN), SizeValueError::NonFinitePixels),
            (
                SizeValue::from("5px;margin:20px"),
                SizeValueError::InvalidCss,
            ),
        ] {
            let position = DialogPosition {
                bottom: Some(offset),
                ..DialogPosition::default()
            };
            assert_eq!(position.css(), Err(error));
        }
    }
}
