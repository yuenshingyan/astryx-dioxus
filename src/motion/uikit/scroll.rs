//! Astryx's measured UIScrollView table. None of its rows are tempo roles.

mod constants;

pub(crate) use self::constants::{BOUNCE, DELAYS_CONTENT_TOUCHES_MS, NORMAL_DECELERATION_RATE};

#[cfg(target_arch = "wasm32")]
mod table;

#[cfg(target_arch = "wasm32")]
pub(crate) use self::table::{register_scroll_table, scroll};
