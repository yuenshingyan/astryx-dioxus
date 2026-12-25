#[cfg(target_arch = "wasm32")]
mod browser;
mod component;
mod dialog_context;
mod dialog_header;
mod use_imperative_dialog;

pub use component::{Dialog, DialogPosition, DialogProps, DialogPurpose, DialogVariant};

pub use dialog_header::{DialogHeader, DialogHeaderEdgeCompensation, DialogHeaderProps};
pub use use_imperative_dialog::{
    ImperativeDialog, ImperativeDialogOptions, use_imperative_dialog,
    use_imperative_dialog_with_options,
};
