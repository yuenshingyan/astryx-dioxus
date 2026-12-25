mod app_shell_mobile_context;
#[cfg(target_arch = "wasm32")]
mod browser;
mod component;

pub use component::{
    AppShell, AppShellBreakpoint, AppShellMobileConfig, AppShellMobileContent, AppShellMobileNav,
    AppShellProps, AppShellVariant,
};

pub use app_shell_mobile_context::{
    AppShellMobileContext, AppShellMobileProvider, AppShellMobileProviderProps,
    AppShellMobileState, use_app_shell_mobile,
};
