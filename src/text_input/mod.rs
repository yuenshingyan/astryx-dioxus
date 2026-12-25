mod component;
#[cfg(target_arch = "wasm32")]
mod form_reset;
mod tooltip;

pub use component::{TextInput, TextInputChangeAction, TextInputProps, TextInputType};
