//! Isolated root-registry, provider, raw-artwork and source recipe diagnostics.
use std::error::Error;

use dioxus::prelude::*;

use astryx_dioxus::{
    Icon, IconEntry, IconFactory, IconRequest, IconSize, IconSource, STYLES, Theme, ThemeMode,
    ThemeName, register_theme, use_icon,
};

#[path = "showcase/use_icon.rs"]
mod recipe;
use recipe::UseIconHookUsage;

fn factory(marker: &'static str, request: IconRequest) -> Element {
    rsx! { svg { xmlns: "http://www.w3.org/2000/svg", view_box: "0 0 24 24", width: "1em", height: "1em", fill: "currentColor", "aria-hidden": "true", "data-registry": marker, "data-request-size": request.size.as_str(), "data-request-variant": request.variant,
        path { d: "M4 4h16v16H4z" }
    } }
}
fn a(request: IconRequest) -> Element {
    factory("a", request)
}
fn a_replaced(request: IconRequest) -> Element {
    factory("a-replaced", request)
}
fn b(request: IconRequest) -> Element {
    factory("b", request)
}
fn provider(request: IconRequest) -> Element {
    factory("provider", request)
}
fn global(request: IconRequest) -> Element {
    factory("global", request)
}
fn empty(_: IconRequest) -> Element {
    VNode::empty()
}

fn root_theme(
    name: &str,
    renderer: IconFactory,
    has_conditional: bool,
) -> Result<ThemeName, Box<dyn Error>> {
    let mut entries = vec![
        ("success".into(), renderer),
        ("richtext:bold".into(), renderer),
        ("app:empty".into(), empty as IconFactory),
    ];
    if has_conditional {
        entries.push(("app:conditional".into(), renderer));
    }
    Ok(ThemeName::new(name)?.with_icon_factories(entries)?)
}

fn main() -> Result<(), Box<dyn Error>> {
    register_theme(root_theme("use-icon-root-a", a, false)?);
    register_theme(root_theme("use-icon-root-b", b, true)?);
    IconEntry::register_factories([
        ("richtext:bold".into(), global as IconFactory),
        ("app:empty".into(), global as IconFactory),
        ("app:global".into(), global as IconFactory),
    ])?;
    dioxus::launch(App);
    Ok(())
}

#[derive(Clone, Copy)]
enum RootName {
    A,
    B,
    Missing,
    Empty,
    Unknown,
}
fn set_root(name: RootName) {
    #[cfg(target_arch = "wasm32")]
    if let Some(root) = web_sys::window()
        .and_then(|window| window.document())
        .and_then(|document| document.document_element())
    {
        const THEME_ATTRIBUTE: &str = "data-astryx-theme";
        let value = match name {
            RootName::A => Some("use-icon-root-a"),
            RootName::B => Some("use-icon-root-b"),
            RootName::Missing => None,
            RootName::Empty => Some(""),
            RootName::Unknown => Some("use-icon-unknown"),
        };
        let _ = if let Some(value) = value {
            root.set_attribute(THEME_ATTRIBUTE, value)
        } else {
            root.remove_attribute(THEME_ATTRIBUTE)
        };
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = name;
}

#[component]
fn App() -> Element {
    let mut has_readers = use_signal(|| false);
    let mut is_named = use_signal(|| false);
    let mut has_recipe = use_signal(|| false);
    let mut revision = use_signal(|| 0_u32);
    let mut failure = use_signal(|| None::<String>);
    let mut callback_artwork = use_signal(|| rsx! {});
    let provider_theme = use_hook(|| {
        ThemeName::new("use-icon-root-a")
            .map_err(|err| err.to_string())
            .and_then(|theme| {
                theme
                    .with_icon_factories([("success".into(), provider as IconFactory)])
                    .map_err(|err| err.to_string())
            })
    });
    let provider_theme = match provider_theme {
        Ok(theme) => theme,
        Err(err) => return rsx! { p { role: "alert", "Provider configuration failed: {err}" } },
    };
    let switched = if is_named() {
        IconSource::Name("success".into())
    } else {
        IconSource::Artwork(rsx! { svg { "data-direct": "true" } })
    };
    rsx! {
        style { "{STYLES}" }
        main { id: "use-icon-diagnostics", style: "padding:24px",
            h1 { "useIcon diagnostics" }
            div {
                button { id: "icon-root-a", onclick: move |_| set_root(RootName::A), "Root A" }
                button { id: "icon-root-b", onclick: move |_| set_root(RootName::B), "Root B" }
                button { id: "icon-root-missing", onclick: move |_| set_root(RootName::Missing), "Remove root name" }
                button { id: "icon-root-empty", onclick: move |_| set_root(RootName::Empty), "Empty root name" }
                button { id: "icon-root-unknown", onclick: move |_| set_root(RootName::Unknown), "Unknown root name" }
                button { id: "icon-readers", onclick: move |_| has_readers.toggle(), "Toggle root readers" }
                button { id: "icon-switch-kind", onclick: move |_| is_named.toggle(), "Toggle named/direct artwork" }
                button { id: "icon-replace-root", onclick: move |_| {
                    match root_theme("use-icon-root-a", a_replaced, false) {
                        Ok(theme) => { register_theme(theme); revision += 1; },
                        Err(err) => failure.set(Some(err.to_string())),
                    }
                }, "Replace registered A and rerender caller" }
                button { id: "icon-callback", onclick: move |_| callback_artwork.set(use_icon("success")), "Construct raw artwork in callback" }
                button { id: "icon-callback-clear", onclick: move |_| callback_artwork.set(rsx! {}), "Remove callback artwork" }
                button { id: "icon-recipe", onclick: move |_| has_recipe.toggle(), "Toggle source recipe" }
            }
            output { id: "icon-revision", "{revision()}" }
            if let Some(err) = failure() { p { role: "alert", "Registry update failed: {err}" } }
            if has_readers() { RootReaders { revision: revision() } }
            div { id: "icon-kind-switch", Icon { icon: switched, label: "Kind switch artwork", size: IconSize::Small } }
            Theme { theme: provider_theme, mode: ThemeMode::Light,
                ProviderReaders { on_retain: move |node| callback_artwork.set(node) }
                div { id: "icon-callback-slot", {callback_artwork()} }
            }
            Theme { theme: ThemeName::CORE, mode: ThemeMode::Light, DefaultGlyphs {} }
            if has_recipe() { div { role: "group", "aria-label": "Source Status Row recipe", UseIconHookUsage {} } }
        }
    }
}

#[component]
fn ProviderReaders(on_retain: EventHandler<Element>) -> Element {
    rsx! {
        div { id: "icon-provider-success", {use_icon("success")} }
        div { id: "icon-provider-fallback", {use_icon("richtext:bold")} }
        Icon { icon: "success", label: "Provider success", size: IconSize::Small }
        button { id: "icon-provider-callback", onclick: move |_| on_retain.call(use_icon("success")), "Retain provider artwork in callback" }
    }
}

#[component]
fn RootReaders(revision: u32) -> Element {
    let _ = revision;
    rsx! {
        section { id: "icon-root-readers", style: "font-size:18px;color:rgb(12, 34, 56)",
            for (id, name) in [("success", "success"), ("extension", "richtext:bold"), ("empty", "app:empty"), ("conditional", "app:conditional"), ("default", "clock")] {
                div { key: "{id}", id: "icon-root-{id}", {use_icon(name)} }
            }
            Icon { icon: "success", label: "Root success", size: IconSize::Large, class: format!("revision-{revision}") }
        }
    }
}

#[component]
fn DefaultGlyphs() -> Element {
    const NAMES: [&str; 29] = [
        "close",
        "chevronDown",
        "chevronLeft",
        "chevronRight",
        "chevronsLeft",
        "chevronsRight",
        "check",
        "success",
        "error",
        "warning",
        "info",
        "calendar",
        "clock",
        "externalLink",
        "menu",
        "moreHorizontal",
        "search",
        "upload",
        "arrowUp",
        "arrowDown",
        "arrowsUpDown",
        "funnel",
        "eyeSlash",
        "viewColumns",
        "copy",
        "checkDouble",
        "wrench",
        "stop",
        "microphone",
    ];
    rsx! { details { id: "icon-default-glyphs", summary { "Default glyphs" }
        for name in NAMES { span { key: "{name}", "data-glyph-name": name, {use_icon(name)} } }
    } }
}
