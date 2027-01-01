#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
mod browser_timeout;
mod component;
#[cfg(target_arch = "wasm32")]
mod copy_timestamp;
mod format_instant;
mod timestamp_hover_card;

pub use component::{
    Timestamp, TimestampFormat, TimestampProps, TimestampTooltipEntry, TimestampTooltipFormat,
    TimestampValue, TimestampWithOptions, TimestampWithOptionsProps,
};
