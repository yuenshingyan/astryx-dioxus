use dioxus::prelude::*;

use crate::{ButtonVariant, SizeValue};

use super::component::AlertDialog;

/// Content and actions for an imperative alert.
#[derive(Clone)]
pub struct AlertDialogOptions {
    /// The question naming the alert.
    pub title: String,
    /// A description of the consequences of confirming.
    pub description: String,
    /// The confirmation button label.
    pub action_label: String,
    /// Called on confirmation without implicitly closing the alert.
    pub on_action: EventHandler<()>,
    /// Overrides the default Cancel label.
    pub cancel_label: Option<String>,
    /// Overrides the default destructive variant.
    pub action_variant: ButtonVariant,
    /// Shows a busy spinner on the confirmation button.
    pub is_action_loading: bool,
    /// Shows a nonmodal preview rather than a modal dialog.
    pub is_inline: bool,
    /// Overrides the responsive default width.
    pub width: Option<SizeValue>,
}

impl AlertDialogOptions {
    /// Builds an alert with a destructive confirmation and standard Cancel.
    pub fn new(
        title: impl Into<String>,
        description: impl Into<String>,
        action_label: impl Into<String>,
        on_action: EventHandler<()>,
    ) -> Self {
        Self {
            title: title.into(),
            description: description.into(),
            action_label: action_label.into(),
            on_action,
            cancel_label: None,
            action_variant: ButtonVariant::Destructive,
            is_action_loading: false,
            is_inline: false,
            width: None,
        }
    }
}

/// The commands, open state, and renderable element of an imperative alert.
pub struct ImperativeAlertDialog {
    /// Opens the dialog with the supplied options. This callback can be copied into handlers.
    pub show: Callback<AlertDialogOptions>,
    /// Closes the dialog. Copy this callback into a confirmation handler to close explicitly.
    pub hide: Callback<()>,
    /// Whether the dialog is requested open on this render.
    pub is_open: bool,
    /// Render this in the component that owns the hook.
    pub element: Element,
}

impl ImperativeAlertDialog {
    /// Opens the dialog with the supplied options.
    pub fn show(&self, options: AlertDialogOptions) {
        self.show.call(options);
    }

    /// Closes the dialog.
    pub fn hide(&self) {
        self.hide.call(());
    }
}

/// Provides a `show`/`hide` API without caller-owned visibility state.
pub fn use_imperative_alert_dialog() -> ImperativeAlertDialog {
    let mut options = use_signal(|| None::<AlertDialogOptions>);
    let mut open = use_signal(|| false);
    let show = use_callback(move |next| {
        options.set(Some(next));
        open.set(true);
    });
    let hide = use_callback(move |()| open.set(false));
    let is_open = open();
    let element = match options() {
        Some(props) => rsx! {
            AlertDialog {
                is_open,
                on_open_change: move |is_open: bool| { if !is_open { hide.call(()); } },
                title: props.title,
                description: props.description,
                action_label: props.action_label,
                on_action: props.on_action,
                cancel_label: props.cancel_label.unwrap_or_else(|| "Cancel".to_owned()),
                action_variant: props.action_variant,
                is_action_loading: props.is_action_loading,
                is_inline: props.is_inline,
                width: props.width,
            }
        },
        None => VNode::empty(),
    };
    ImperativeAlertDialog {
        show,
        hide,
        is_open,
        element,
    }
}
