// Adapted from Astryx Icon/globalIconRegistry.tsx. See THIRD_PARTY_NOTICES.md.

use std::cell::RefCell;
use std::collections::HashMap;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::rc::Rc;
use std::sync::{LazyLock, PoisonError, RwLock};

use dioxus::prelude::*;

use super::IconSize;
use super::default_icons::default_icon;
use crate::theme::{ThemeName, resolve_theme_icon};

/// Size and optional application-defined variant supplied to registry artwork.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IconRequest {
    /// Resolved Icon size.
    pub size: IconSize,
    /// Optional renderer-specific variant.
    pub variant: Option<String>,
}

/// Artwork or a pure synchronous size-aware renderer. Empty output is final.
#[derive(Clone)]
pub enum IconEntry {
    /// Caller-provided decorative artwork.
    Node(Element),
    /// Produce artwork for the requested size/variant.
    Renderer(Rc<dyn Fn(IconRequest) -> Element>),
}

/// Builds icon artwork on the calling thread from a resolved request.
pub type IconFactory = fn(IconRequest) -> Element;

static FACTORIES: LazyLock<RwLock<HashMap<String, IconFactory>>> =
    LazyLock::new(|| RwLock::new(HashMap::new()));

impl IconEntry {
    /// Register process-wide artwork factories at bootstrap, before rendering.
    ///
    /// Each factory builds artwork on the calling thread rather than sharing
    /// virtual nodes across threads. UI-thread entries from [`register_icons`]
    /// take precedence. Factories must be synchronous and side-effect free;
    /// returning `VNode::empty()` suppresses the glyph instead of falling back.
    pub fn register_factories(
        icons: impl IntoIterator<Item = (String, IconFactory)>,
    ) -> Result<(), InvalidIconName> {
        let entries = validated_entries(icons)?;
        FACTORIES
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .extend(entries);
        Ok(())
    }
}

/// A global icon key was empty or contained control characters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InvalidIconName;

impl Display for InvalidIconName {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(
            "icon registration failed: keys must be nonempty and contain no control characters",
        )
    }
}
impl Error for InvalidIconName {}

thread_local! {
    static REGISTRY: RefCell<HashMap<String, IconEntry>> = RefCell::new(HashMap::new());
}

/// Merge global overrides on the UI thread, preserving other registered keys.
/// Register before mounting; this setter does not trigger a renderer update.
/// Keys are open, including library namespaces such as `editor:bold`.
/// This is the global extension seam, not a Theme provider or a builtin catalog.
pub fn register_icons(
    icons: impl IntoIterator<Item = (String, IconEntry)>,
) -> Result<(), InvalidIconName> {
    let entries = validated_entries(icons)?;
    REGISTRY.with(|registry| registry.borrow_mut().extend(entries));
    Ok(())
}

pub(crate) fn validated_entries<T>(
    icons: impl IntoIterator<Item = (String, T)>,
) -> Result<Vec<(String, T)>, InvalidIconName> {
    icons
        .into_iter()
        .map(|(name, entry)| {
            if name.is_empty() || name.chars().any(char::is_control) {
                Err(InvalidIconName)
            } else {
                Ok((name, entry))
            }
        })
        .collect()
}

/// Resolve a global extension at medium size, or use the caller's fallback.
/// Registered empty artwork never silently falls back.
pub fn get_extended_icon(name: &str, fallback: Element) -> Element {
    resolve_icon(
        name,
        IconRequest {
            size: IconSize::Medium,
            variant: None,
        },
        fallback,
    )
}

pub(crate) fn resolve_icon(name: &str, request: IconRequest, fallback: Element) -> Element {
    resolve_global(name, request).unwrap_or(fallback)
}

pub(super) fn resolve_named_icon(name: &str, size: IconSize, theme: Option<&ThemeName>) -> Element {
    if let Some(glyph) = resolve_theme_icon(
        theme,
        name,
        IconRequest {
            size,
            variant: None,
        },
    ) {
        return glyph;
    }
    resolve_global(
        name,
        IconRequest {
            size,
            variant: None,
        },
    )
    .unwrap_or_else(|| default_icon(name))
}

fn resolve_global(name: &str, request: IconRequest) -> Option<Element> {
    let entry = REGISTRY.with(|registry| registry.borrow().get(name).cloned());
    if let Some(entry) = entry {
        return Some(match entry {
            IconEntry::Node(node) => node,
            IconEntry::Renderer(renderer) => renderer(request),
        });
    }
    let factory = FACTORIES
        .read()
        .unwrap_or_else(PoisonError::into_inner)
        .get(name)
        .copied();
    factory.map(|factory| factory(request))
}

#[cfg(test)]
mod tests {
    use std::rc::Rc;

    use dioxus::prelude::*;

    use super::{IconEntry, IconRequest, get_extended_icon, register_icons, resolve_icon};
    use crate::icon::IconSize;

    #[test]
    fn global_renderers_receive_the_actual_size_and_empty_output_is_final() {
        assert!(
            register_icons([
                (
                    "registry-test:renderer".into(),
                    IconEntry::Renderer(Rc::new(
                        |request| rsx! { span { "{request.size.as_str()}" } }
                    ))
                ),
                ("registry-test:empty".into(), IconEntry::Node(rsx! {})),
            ])
            .is_ok()
        );
        let mut dom = VirtualDom::new(|| {
            resolve_icon(
                "registry-test:renderer",
                IconRequest {
                    size: IconSize::ExtraSmall,
                    variant: None,
                },
                rsx! { "Fallback" },
            )
        });
        dom.rebuild_in_place();
        assert!(dioxus_ssr::render(&dom).contains("xsm"));
        let mut empty =
            VirtualDom::new(|| get_extended_icon("registry-test:empty", rsx! { "Fallback" }));
        empty.rebuild_in_place();
        assert!(!dioxus_ssr::render(&empty).contains("Fallback"));
    }

    #[test]
    fn invalid_registration_is_atomic_and_fallback_remains_available() {
        assert!(
            register_icons([
                (
                    "registry-test:valid".into(),
                    IconEntry::Node(rsx! { span { "Should not commit" } })
                ),
                (String::new(), IconEntry::Node(rsx! {}))
            ])
            .is_err()
        );
        let mut dom = VirtualDom::new(|| {
            get_extended_icon("registry-test:valid", rsx! { span { "Fallback" } })
        });
        dom.rebuild_in_place();
        assert!(dioxus_ssr::render(&dom).contains("Fallback"));
    }
}
