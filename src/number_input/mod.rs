pub use component::{NumberInput, NumberInputProps};

mod component;
#[cfg(target_arch = "wasm32")]
mod native;
mod number_input_commit;
mod number_parser;
