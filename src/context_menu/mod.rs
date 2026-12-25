pub use component::{ContextMenu, ContextMenuProps, ContextMenuTriggerAs};

#[cfg(target_arch = "wasm32")]
mod browser;
mod component;
