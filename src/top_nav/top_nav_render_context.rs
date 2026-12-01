use dioxus::prelude::*;

/// The surrounding Top Nav surface, not a menu style.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub enum TopNavRenderMode {
    /// The full desktop navigation bar.
    #[default]
    Default,
    /// The compact mobile header, where mega menu triggers are hidden.
    MobileBar,
    /// Navigation content inside a mobile drawer.
    Drawer,
}

#[derive(Clone, Copy)]
struct TopNavRenderContext(ReadSignal<TopNavRenderMode>);

/// Supplies a render mode to Top Nav descendants without adding a DOM wrapper.
/// Use `Drawer` around mega menus composed inside `MobileNav`.
#[component]
pub fn TopNavRenderProvider(mode: TopNavRenderMode, children: Element) -> Element {
    let mut current = use_signal(|| mode);
    use_context_provider(|| TopNavRenderContext(current.into()));
    if *current.peek() != mode {
        current.set(mode);
    }
    children
}

pub(super) fn use_top_nav_render_mode() -> TopNavRenderMode {
    try_consume_context::<TopNavRenderContext>()
        .map_or_else(TopNavRenderMode::default, |context| (context.0)())
}
