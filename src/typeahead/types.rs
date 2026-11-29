use std::future::Future;
use std::pin::Pin;
use std::rc::Rc;

use dioxus::prelude::*;

use super::BaseTypeaheadOption;
use crate::FieldStatusPlacement;

/// Placement of a Typeahead validation message.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TypeaheadStatusPlacement {
    /// Overlap the control's border.
    #[default]
    Attached,
    /// Show a message below the control.
    Detached,
    /// Reveal the message from a focusable InfoTip in the control.
    Tooltip,
}

impl From<FieldStatusPlacement> for TypeaheadStatusPlacement {
    fn from(placement: FieldStatusPlacement) -> Self {
        match placement {
            FieldStatusPlacement::Attached => Self::Attached,
            FieldStatusPlacement::Detached => Self::Detached,
        }
    }
}

/// One selectable result. IDs must be unique within a search source.
#[derive(Clone, PartialEq)]
pub struct TypeaheadOption {
    /// Stable identity used for selection and incremental results.
    pub id: String,
    /// Text shown in the selected token and default result renderer.
    pub label: String,
    /// Supporting text for the default row.
    pub description: Option<String>,
    /// Optional group heading.
    pub group: Option<String>,
    /// Whether the result is unavailable for selection.
    pub is_disabled: bool,
    /// Replacement row content, taking precedence over `render_item`.
    pub element: Option<Element>,
}

impl From<BaseTypeaheadOption> for TypeaheadOption {
    fn from(item: BaseTypeaheadOption) -> Self {
        Self {
            id: item.id,
            label: item.label,
            description: item.description,
            group: None,
            is_disabled: false,
            element: None,
        }
    }
}

impl From<TypeaheadOption> for BaseTypeaheadOption {
    fn from(item: TypeaheadOption) -> Self {
        Self {
            id: item.id,
            label: item.label,
            description: item.description,
        }
    }
}

/// A publisher scoped to one request. Updates after settlement or cancellation are ignored.
#[derive(Clone)]
pub struct TypeaheadSearchContext(pub(super) Rc<dyn Fn(Vec<TypeaheadOption>)>);

impl TypeaheadSearchContext {
    /// Show partial matches, keeping previously shown IDs first and in order.
    pub fn update(&self, items: Vec<TypeaheadOption>) {
        (self.0)(items);
    }
}

/// A synchronous answer or the caller's pending search operation.
pub enum TypeaheadSearchResult {
    /// The complete answer is already available.
    Ready(Vec<TypeaheadOption>),
    /// The future produces the final answer, optionally publishing partial matches first.
    Pending(Pin<Box<dyn Future<Output = Vec<TypeaheadOption>>>>),
}

/// Search and focus suggestions for a Typeahead.
#[derive(Clone, PartialEq)]
pub enum TypeaheadSearchSource {
    /// Case-insensitive substring matching; bootstrap returns the entries in source order.
    Local(Vec<TypeaheadOption>),
    /// Caller-owned synchronous or asynchronous search.
    Custom {
        /// Receives the query and its partial-results publisher.
        search: Callback<(String, TypeaheadSearchContext), TypeaheadSearchResult>,
        /// Supplies initial suggestions (optional).
        bootstrap: Option<Callback<(), TypeaheadSearchResult>>,
    },
}

/// The listbox and its current state, passed to a custom listbox wrapper.
pub struct TypeaheadListboxRenderProps {
    /// Keep this element in the returned layout to retain arrow navigation.
    pub listbox: Element,
    /// Current input query.
    pub query: String,
    /// A final result is pending.
    pub is_busy: bool,
    /// A nonempty query settled without matches.
    pub is_empty_search: bool,
    /// Dismiss the menu.
    pub close: EventHandler<()>,
}

/// Inputs to a focus-taking dialog menu renderer.
pub struct TypeaheadDialogRenderProps {
    /// Current input query.
    pub query: String,
    /// Dismiss the dialog and return focus.
    pub close: EventHandler<()>,
}

/// Menu semantics and optional custom presentation.
#[derive(Clone, Copy, Default, PartialEq)]
pub enum TypeaheadMenu {
    /// Keep focus on the combobox and use the default result listbox.
    #[default]
    Listbox,
    /// Wrap the result listbox, for example with instructions or an empty-state action.
    CustomListbox(Callback<TypeaheadListboxRenderProps, Element>),
    /// Take focus into a label-named dialog instead of displaying search results.
    Dialog(Callback<TypeaheadDialogRenderProps, Element>),
}

impl TypeaheadMenu {
    pub(super) fn is_dialog(self) -> bool {
        matches!(self, Self::Dialog(_))
    }
}

/// Commands that update the internally owned menu visibility.
#[derive(Clone, Copy, PartialEq)]
pub struct TypeaheadHandle {
    pub(super) open: EventHandler<()>,
    pub(super) close: EventHandler<()>,
}

impl TypeaheadHandle {
    /// Open the dialog or load listbox results for the current query.
    pub fn open(self) {
        self.open.call(());
    }

    /// Dismiss the menu, returning focus if it was a dialog.
    pub fn close(self) {
        self.close.call(());
    }
}
