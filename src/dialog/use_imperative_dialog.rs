use dioxus::prelude::*;

use super::component::{Dialog, DialogPosition, DialogPurpose, DialogVariant};
use crate::{SizeValue, SpacingStep};

/// A patch to an imperative dialog's presentation. Omitted fields leave stored
/// options unchanged; visibility, dismissal callbacks, and content belong to the hook.
///
/// Visibility cannot be supplied through presentation options:
/// ```compile_fail
/// use astryx_dioxus::ImperativeDialogOptions;
/// let _ = ImperativeDialogOptions { is_open: true, ..Default::default() };
/// ```
/// Dismissal cannot be replaced through presentation options:
/// ```compile_fail
/// use astryx_dioxus::ImperativeDialogOptions;
/// let _ = ImperativeDialogOptions { on_open_change: (), ..Default::default() };
/// ```
/// Content is supplied to `show`, not through presentation options:
/// ```compile_fail
/// use astryx_dioxus::ImperativeDialogOptions;
/// let _ = ImperativeDialogOptions { children: (), ..Default::default() };
/// ```
#[derive(Clone, Default)]
pub struct ImperativeDialogOptions {
    /// Standard or fullscreen geometry.
    pub variant: Option<DialogVariant>,
    /// Escape and backdrop dismissal policy.
    pub purpose: Option<DialogPurpose>,
    /// Explicit accessible name passed to Dialog.
    pub label: Option<String>,
    /// ID of a caller-rendered title, overriding the accessible name.
    pub labelled_by: Option<String>,
    /// Preferred width of the standard surface.
    pub width: Option<SizeValue>,
    /// Maximum height of the standard surface.
    pub max_height: Option<SizeValue>,
    /// Explicit padding from the spacing scale, including zero.
    pub padding: Option<SpacingStep>,
    /// Static logical offsets for a standard modal.
    pub position: Option<DialogPosition>,
    /// Render an inline preview instead of a native modal.
    pub is_inline: Option<bool>,
    /// Additional CSS class on the surface.
    pub class: Option<String>,
    /// Standard Dialog attributes, replaced individually by name and namespace.
    /// Dialog continues to filter attributes it owns.
    pub attributes: Vec<Attribute>,
}

impl ImperativeDialogOptions {
    fn apply(&mut self, patch: Self) {
        self.variant = patch.variant.or(self.variant);
        self.purpose = patch.purpose.or(self.purpose);
        self.label = patch.label.or_else(|| self.label.take());
        self.labelled_by = patch.labelled_by.or_else(|| self.labelled_by.take());
        self.width = patch.width.or_else(|| self.width.take());
        self.max_height = patch.max_height.or_else(|| self.max_height.take());
        self.padding = patch.padding.or(self.padding);
        self.position = patch.position.or_else(|| self.position.take());
        self.is_inline = patch.is_inline.or(self.is_inline);
        self.class = patch.class.or_else(|| self.class.take());
        for attribute in patch.attributes {
            self.attributes.retain(|previous| {
                previous.name != attribute.name || previous.namespace != attribute.namespace
            });
            self.attributes.push(attribute);
        }
    }
}

/// The commands, visibility, and renderable element of an imperative dialog.
pub struct ImperativeDialog {
    /// Copy into an event handler to show new content with an optional presentation patch.
    pub show: Callback<(Element, Option<ImperativeDialogOptions>)>,
    /// Copy into an event handler to close the dialog.
    pub hide: Callback<()>,
    /// Whether the dialog is requested open on this render.
    pub is_open: bool,
    /// Render this element in the component that owns the hook.
    pub element: Element,
}

impl ImperativeDialog {
    /// Open or replace the dialog's content. Pass `None` to keep its options.
    pub fn show(&self, content: Element, options: Option<ImperativeDialogOptions>) {
        self.show.call((content, options));
    }

    /// Close the dialog without clearing its content or options.
    pub fn hide(&self) {
        self.hide.call(());
    }
}

/// Create an initially closed dialog with the standard Dialog defaults.
pub fn use_imperative_dialog() -> ImperativeDialog {
    use_imperative_dialog_with_options(ImperativeDialogOptions::default())
}

/// Create an initially closed dialog with caller-supplied defaults.
/// Later `show` patches merge into the stored options, including across closes.
/// Initial defaults are stored once. On each render, current defaults are overlaid
/// with stored options, so changed defaults affect only fields not already stored.
/// `None` leaves a field unchanged; it does not clear a previously stored value.
pub fn use_imperative_dialog_with_options(
    default_options: ImperativeDialogOptions,
) -> ImperativeDialog {
    let mut is_open = use_signal(|| false);
    let mut content = use_signal(VNode::empty);
    let mut options = use_signal(|| default_options.clone());
    let show = use_callback(
        move |(next, patch): (Element, Option<ImperativeDialogOptions>)| {
            if let Some(patch) = patch {
                options.write().apply(patch);
            }
            content.set(next);
            is_open.set(true);
        },
    );
    let hide = use_callback(move |()| is_open.set(false));
    let is_open = is_open();
    let mut props = default_options;
    props.apply(options());
    let element = rsx! {
        Dialog {
            is_open,
            on_open_change: move |next: bool| { if !next { hide.call(()); } },
            variant: props.variant.unwrap_or_default(),
            purpose: props.purpose.unwrap_or_default(),
            label: props.label.unwrap_or_default(),
            labelled_by: props.labelled_by,
            width: props.width,
            max_height: props.max_height,
            padding: props.padding,
            position: props.position,
            is_inline: props.is_inline.unwrap_or_default(),
            class: props.class.unwrap_or_default(),
            attributes: props.attributes,
            {content()}
        }
    };
    ImperativeDialog {
        show,
        hide,
        is_open,
        element,
    }
}
