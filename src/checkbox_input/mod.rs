#[cfg(target_arch = "wasm32")]
mod browser;
mod component;

pub use component::{
    CheckboxInput, CheckboxInputChangeAction, CheckboxInputLabelIcon, CheckboxInputProps,
};
