#[cfg(target_arch = "wasm32")]
mod browser;
mod component;
mod mobile_nav_toggle;

pub use component::{MobileNav, MobileNavProps, MobileNavSide};

pub use mobile_nav_toggle::{MobileNavToggle, MobileNavToggleProps};
