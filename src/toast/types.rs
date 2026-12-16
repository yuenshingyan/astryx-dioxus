use std::rc::Rc;

use dioxus::prelude::*;

use super::{ToastDismissReason, ToastType};

/// The viewport edge at which the newest toast appears.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastPosition {
    TopStart,
    TopEnd,
    BottomStart,
    #[default]
    BottomEnd,
}

impl ToastPosition {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::TopStart => "top-start",
            Self::TopEnd => "top-end",
            Self::BottomStart => "bottom-start",
            Self::BottomEnd => "bottom-end",
        }
    }
}

/// Toast-only edge offsets, in CSS pixels. `None` inherits the layer inset;
/// `Some(0)` clears that reservation for toasts. This follows the documented
/// replacement contract rather than the pinned runtime's truthiness check.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ToastInset {
    pub top: Option<i32>,
    pub bottom: Option<i32>,
    pub start: Option<i32>,
    pub end: Option<i32>,
}

/// How a new toast meets an existing toast with the same nonempty ID.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ToastCollisionBehavior {
    #[default]
    Overwrite,
    Ignore,
}

/// A repeatable, ID-bound request to dismiss one notification manually.
pub type ToastDismissFn = Rc<dyn Fn()>;

/// Shows a notification and returns its dismiss function.
pub type ShowToastFn = Rc<dyn Fn(ToastOptions) -> ToastDismissFn>;

/// Resolved content and settings passed to a custom toast layout.
pub struct ToastContentRenderProps {
    pub body: Element,
    pub end_content: Option<Element>,
    pub r#type: ToastType,
    pub is_auto_hide: bool,
    pub auto_hide_duration: u32,
    pub dismiss: ToastDismissFn,
}

/// Renders the inside of the card, including any dismissal control.
pub type ToastContentRenderFn = Rc<dyn Fn(ToastContentRenderProps) -> Element>;

/// Options for an imperative hosted notification. Info toasts time out after
/// five seconds by default; error toasts persist unless explicitly timed.
#[derive(Clone)]
pub struct ToastOptions {
    pub body: Element,
    pub r#type: ToastType,
    /// Set to `Some(false)` for unique information or actions that must remain
    /// available. The application is responsible for meeting WCAG 2.2.1.
    pub is_auto_hide: Option<bool>,
    pub auto_hide_duration: Option<u32>,
    pub end_content: Option<Element>,
    pub render_content: Option<ToastContentRenderFn>,
    pub unique_id: Option<String>,
    pub collision_behavior: ToastCollisionBehavior,
    pub on_hide: Option<Rc<dyn Fn(ToastDismissReason)>>,
}

impl ToastOptions {
    /// Creates an info notification with the supplied body and default timing.
    pub fn new(body: Element) -> Self {
        Self {
            body,
            r#type: ToastType::default(),
            is_auto_hide: None,
            auto_hide_duration: None,
            end_content: None,
            render_content: None,
            unique_id: None,
            collision_behavior: ToastCollisionBehavior::default(),
            on_hide: None,
        }
    }
}

#[derive(Clone)]
pub(crate) struct ToastEntry {
    pub id: u64,
    pub row_key: u64,
    pub options: ToastOptions,
    pub is_exiting: bool,
}

impl PartialEq for ToastEntry {
    fn eq(&self, other: &Self) -> bool {
        // Options are immutable for a given notification ID.
        self.id == other.id && self.is_exiting == other.is_exiting
    }
}
