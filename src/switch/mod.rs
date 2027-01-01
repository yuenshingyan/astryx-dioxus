#[cfg(target_arch = "wasm32")]
mod browser;
mod component;
#[cfg(target_arch = "wasm32")]
mod switch_fill;
#[cfg(all(test, not(target_arch = "wasm32")))]
#[path = "../motion/uikit/switch.rs"]
mod switch_measurements;
#[cfg(any(target_arch = "wasm32", test))]
mod switch_touch;
#[cfg(target_arch = "wasm32")]
mod use_switch_touch;

pub use component::{
    Switch, SwitchChangeAction, SwitchLabelPosition, SwitchLabelSpacing, SwitchProps,
};
