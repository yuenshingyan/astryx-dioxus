// Adapted from Astryx theme/themeRegistry.ts. See THIRD_PARTY_NOTICES.md.
use std::collections::BTreeMap;
use std::sync::{LazyLock, PoisonError, RwLock};

use super::component::ThemeName;

static THEMES: LazyLock<RwLock<BTreeMap<String, ThemeName>>> =
    LazyLock::new(|| RwLock::new(BTreeMap::new()));

/// Registers a complete theme definition by name, replacing that name's old value.
///
/// Call explicitly at application initialization. Registration does not change
/// the document root, mutate mounted providers, or trigger a renderer update.
/// Definitions contain thread-safe factory pointers, not UI-thread virtual nodes.
pub fn register_theme(theme: ThemeName) {
    THEMES
        .write()
        .unwrap_or_else(PoisonError::into_inner)
        .insert(theme.as_str().to_owned(), theme);
}

/// Looks up a registered definition. Empty and unregistered names return None.
/// The result is a clone; changing it cannot mutate the registered definition.
pub fn get_registered_theme(name: &str) -> Option<ThemeName> {
    THEMES
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .get(name)
        .cloned()
}

/// Returns a detached snapshot of all registered definitions, keyed by name.
pub fn get_registered_themes() -> BTreeMap<String, ThemeName> {
    THEMES
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}
