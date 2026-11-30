use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::layout::padding::spacing_step_css;
use crate::{DialogPurpose, LayerContentBoundary, SizeValue, SpacingStep};

/// Logical edge of the drawer panel.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum DrawerSide {
    Start,
    #[default]
    End,
}

/// Unstable Drawer options. These may change or be removed in a patch release.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct DrawerExperimental {
    /// Fill the viewport at the mobile breakpoint instead of leaving a page reveal.
    pub is_full_width_on_mobile: bool,
}

/// A controlled side panel. Supply an accessible label and a visible exit, such as
/// a DrawerHeader with an `on_open_change` callback. Compose drawers as siblings.
/// Mark a focusable descendant with `data-autofocus` to focus it on open. Keep
/// the last-selected content rendered when closing so it remains visible on exit.
#[component]
pub fn Drawer(
    is_open: bool,
    on_open_change: EventHandler<bool>,
    children: Element,
    #[props(default)] side: DrawerSide,
    #[props(default)] purpose: DialogPurpose,
    /// Accessible name. Supply a descriptive label; the default is for compatibility.
    #[props(default = "Drawer".to_owned())]
    label: String,
    #[props(default)] labelled_by: Option<String>,
    /// Desktop width budget, capped to leave a 56px reveal at or below 640px.
    #[props(default)]
    width: Option<SizeValue>,
    /// Content inset; omit to use the Drawer theme's padding, or pass zero for full bleed.
    #[props(default)]
    padding: Option<SpacingStep>,
    /// Use a modal dialog with a scrim. Disable for a non-modal manual popover.
    #[props(default = true)]
    has_scrim: bool,
    /// Options outside the stable Drawer API.
    #[props(default)]
    experimental: Option<DrawerExperimental>,
) -> Element {
    let mut exit_side = use_signal(|| side);
    if is_open && *exit_side.peek() != side {
        exit_side.set(side);
    }
    let side = if is_open { side } else { *exit_side.peek() };
    let owner = use_hook(|| format!("astryx-drawer-{}", current_scope_id().0));
    let mount_owner = owner.clone();
    let request_close = use_callback(move |()| on_open_change.call(false));
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    let width = width
        .as_ref()
        .map(SizeValue::as_css)
        .transpose()?
        .unwrap_or_else(|| "400px".into());
    let padding = padding.map(spacing_step_css);
    let mut style = format!("--_drawer-width:{width};");
    if let Some(padding) = padding {
        style.push_str(&format!("--_drawer-padding:{padding};"));
    }
    let is_full_width = experimental.is_some_and(|options| options.is_full_width_on_mobile);
    let role = (has_scrim && purpose == DialogPurpose::Required).then_some("alertdialog");
    let purpose = match purpose {
        DialogPurpose::Info => "info",
        DialogPurpose::Form => "form",
        DialogPurpose::Required => "required",
    };
    let side = match side {
        DrawerSide::Start => "start",
        DrawerSide::End => "end",
    };
    rsx! {
        dialog { class: "astryx-drawer", "data-side": side, "data-purpose": purpose,
            "data-open": is_open.to_string(), "data-astryx-drawer-owner": owner, style,
            "data-has-scrim": has_scrim.to_string(), "data-full-width": is_full_width.then_some("true"),
            role, "aria-label": label, "aria-labelledby": labelled_by,
            onclick: move |event| event.stop_propagation(),
            onmounted: move |_| {
                if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                let mut eval = document::eval(include_str!("use_drawer_dialog_presence.js"));
                let _ = eval.send(mount_owner.clone());
                controller.set(Some(eval));
                spawn(async move {
                    while eval.recv::<bool>().await.is_ok() { request_close.call(()); }
                });
            },
            // Keep the native fallback separate from the controller's caller-marker search.
            div { class: "astryx-drawer__content", tabindex: -1, autofocus: true,
                LayerContentBoundary { {children} }
            }
        }
    }
}
