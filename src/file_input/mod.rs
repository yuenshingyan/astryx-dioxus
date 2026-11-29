pub use component::{FileInput, FileInputProps};
pub use selection::{FileInputChangeAction, FileInputSelection};

mod component;
mod selection;

/// Presentation and drop behavior of the file picker.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum FileInputMode {
    /// Compact picker; drag and drop is not handled by the component.
    #[default]
    Input,
    /// Dashed surface that also accepts dropped files.
    Dropzone,
}

/// FileInput status presentation, including a control-owned tooltip option.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FileInputStatusPlacement {
    /// Overlap the control, including when explicitly requested in dropzone mode.
    Attached,
    /// Show the message below the control.
    Detached,
    /// Reveal the message on a separate focusable help trigger.
    Tooltip,
}
