// Adapted from Meta Astryx, baseline 476a3153417dbf75c565f7df05b0784e94ddd59e.
// See THIRD_PARTY_NOTICES.md.

mod component;
mod define_theme;
mod media_theme;
#[cfg(target_arch = "wasm32")]
pub(crate) mod pattern_media;
mod syntax;
mod theme_motion;
mod theme_registry;
mod tokens;
/// Shared typography contracts owned by the upstream theme module.
pub mod types;
mod use_theme;

pub use component::{InvalidThemeName, Theme, ThemeMode, ThemeName, ThemeProps};
pub use media_theme::{MediaTheme, MediaThemeFallback, MediaThemeMode, MediaThemeProps};
pub use syntax::{
    InvalidSyntaxColor, SyntaxColor, SyntaxTheme, SyntaxThemeDefinition, SyntaxThemePreset,
    SyntaxThemeProps, SyntaxTokenValue,
};

pub use theme_registry::{get_registered_theme, get_registered_themes, register_theme};
pub use tokens::{ResolvedThemeMode, resolve_theme_tokens};
pub use types::{
    InvalidTextName, TextColor, TextDisplay, TextJustify, TextSize, TextType, TextWeight, TextWrap,
    WordBreak,
};
pub use use_theme::ResolvedTheme;
pub(crate) use use_theme::{
    IconThemeLookup, current_icon_theme_lookup, resolve_theme_icon, use_root_icon_theme_definition,
    use_theme_definition,
};
