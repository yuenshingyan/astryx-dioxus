mod component;
#[cfg(target_arch = "wasm32")]
pub(crate) mod feedback;
#[cfg(target_arch = "wasm32")]
mod native;
#[cfg(target_arch = "wasm32")]
mod standalone;
#[cfg(target_arch = "wasm32")]
mod truncation_presentation;
pub(crate) mod use_tooltip;

pub use component::{Tooltip, TooltipProps};
pub use use_tooltip::{TooltipHandle, TooltipRenderOptions, use_tooltip};
