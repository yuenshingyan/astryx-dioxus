use dioxus::core::current_scope_id;
use dioxus::prelude::*;

use crate::app_shell::use_app_shell_mobile;
use crate::{Button, ButtonVariant, Heading, HeadingLevel, Icon};

/// Logical edge at which the mobile drawer opens.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum MobileNavSide {
    /// Follow the trigger's half of the viewport, or use inline-end without a trigger.
    #[default]
    Auto,
    /// Inline-start: left in LTR, right in RTL.
    Start,
    /// Inline-end: right in LTR, left in RTL.
    End,
}

impl MobileNavSide {
    fn as_str(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// A modal navigation drawer. Without explicit state it reads AppShell mobile state.
///
/// `width` is in pixels (default 320), capped at 85vw. Pass `header_text` for a
/// plain heading or `header` for custom content; `header` takes precedence. If
/// neither is supplied, the header row contains just the close button. A non-blank
/// `label` names the dialog and nav landmark, otherwise the plain heading or
/// "Navigation" is used.
#[component]
pub fn MobileNav(
    children: Element,
    #[props(default)] is_open: Option<bool>,
    #[props(default)] on_open_change: Option<EventHandler<bool>>,
    #[props(default)] id: Option<String>,
    #[props(default)] label: String,
    #[props(default)] header: Option<Element>,
    #[props(default)] header_text: Option<String>,
    #[props(default = "Close navigation".to_owned())] close_label: String,
    #[props(default = 320)] width: u32,
    #[props(default)] side: MobileNavSide,
) -> Element {
    let header_text = header_text.filter(|text| header.is_none() && !text.trim().is_empty());
    let label = if label.trim().is_empty() {
        header_text.as_deref().unwrap_or("Navigation").to_owned()
    } else {
        label
    };
    let header = header.or_else(|| {
        header_text.map(|text| {
            rsx! { Heading { level: HeadingLevel::Two, class: "astryx-mobile-nav__title", "{text}" } }
        })
    });
    let close_icon = rsx! {
        Icon { icon: rsx! {
            svg { view_box: "0 0 24 24", fill: "none", stroke: "currentColor", stroke_width: "2",
                stroke_linecap: "round", path { d: "M6 6l12 12M18 6 6 18" }
            }
        } }
    };
    let shell = use_app_shell_mobile();
    let open = is_open.unwrap_or(shell.is_mobile_nav_open);
    let owner = use_hook(|| format!("astryx-mobile-nav-{}", current_scope_id().0));
    let mount_owner = owner.clone();
    let id = id.or(shell.mobile_nav_id).unwrap_or_else(|| owner.clone());
    let request_close = use_callback(move |()| {
        if let Some(handler) = on_open_change {
            handler.call(false);
        } else if is_open.is_none()
            && open
            && let Some(toggle) = shell.toggle_mobile_nav
        {
            toggle.call(());
        }
    });
    let mut controller = use_signal(|| None::<document::Eval>);
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(());
        }
    });
    rsx! {
        dialog { class: "astryx-mobile-nav", id, "aria-label": label.clone(),
            "data-astryx-mobile-nav-owner": owner, "data-open": open.to_string(),
            "data-side": side.as_str(),
            style: format!("--_mobile-nav-width:{}px", width.max(1)),
            onclick: move |event| event.stop_propagation(),
            onmounted: move |_| {
                if let Some(eval) = *controller.peek() { let _ = eval.send(()); }
                let mut eval = document::eval(include_str!("mobile_nav.js"));
                let _ = eval.send(mount_owner.clone());
                controller.set(Some(eval));
                spawn(async move {
                    while eval.recv::<bool>().await.is_ok() { request_close.call(()); }
                });
            },
            div { class: "astryx-mobile-nav__drawer", tabindex: -1, autofocus: true,
                div { class: "astryx-mobile-nav__header", {header}
                    Button { label: close_label, variant: ButtonVariant::Ghost, is_icon_only: true, icon: close_icon,
                        onclick: move |_| request_close.call(()),
                    }
                }
                nav { class: "astryx-mobile-nav__content", "aria-label": label, {children} }
            }
        }
    }
}
