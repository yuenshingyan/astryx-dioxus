use dioxus::prelude::*;

#[derive(Clone, Copy)]
struct LayerDepth(Signal<usize>);

#[cfg(target_arch = "wasm32")]
pub(crate) fn use_layer_depth() -> usize {
    try_consume_context::<LayerDepth>().map_or(0, |depth| (depth.0)())
}

/// Supplies one additional logical layer depth without adding DOM markup.
///
/// Wrap a layer's own content, not its trigger or the application's root.
/// Descendant layers then rank above it even when their DOM is portaled out
/// or they register before their parent. This is independent of Layer's
/// scoped-content, theme, inset and toast contexts.
#[component]
pub fn LayerDepthProvider(children: Element) -> Element {
    let parent = use_hook(try_consume_context::<LayerDepth>);
    let depth = parent.map_or(0, |depth| (depth.0)()) + 1;
    let mut context = use_context_provider(|| LayerDepth(Signal::new(depth)));
    if *context.0.peek() != depth {
        context.0.set(depth);
    }
    children
}
