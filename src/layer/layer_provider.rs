use dioxus::prelude::*;

use super::toast_host::ToastHostOutlet;
use crate::{SizeValue, ToastInset, ToastPosition};

/// Logical viewport edges reserved for persistent UI.
#[derive(Clone, Default, PartialEq)]
pub struct LayerInset {
    pub block_start: Option<SizeValue>,
    pub block_end: Option<SizeValue>,
    pub inline_start: Option<SizeValue>,
    pub inline_end: Option<SizeValue>,
}

/// Toast-only presentation configured by the outermost Layer provider.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LayerToastConfig {
    /// Stack placement; defaults to bottom end.
    pub position: ToastPosition,
    /// Visible count; defaults to five. Zero retains ToastViewport's unlimited behavior.
    pub max_visible: usize,
    /// Per-edge toast overrides. Omitted edges inherit the outer provider inset;
    /// explicit zero removes that edge's reservation only for toasts.
    pub inset: ToastInset,
}

impl Default for LayerToastConfig {
    fn default() -> Self {
        Self {
            position: ToastPosition::default(),
            max_visible: 5,
            inset: ToastInset::default(),
        }
    }
}

impl From<(ToastPosition, usize, ToastInset)> for LayerToastConfig {
    fn from((position, max_visible, inset): (ToastPosition, usize, ToastInset)) -> Self {
        Self {
            position,
            max_visible,
            inset,
        }
    }
}

#[derive(Clone, Copy)]
struct LayerContext(Signal<Option<LayerInset>>);

/// Supplies viewport insets without adding a DOM wrapper. An omitted inset
/// inherits from the nearest provider; a supplied inset replaces all edges.
/// An empty inset clears the reservation for this subtree.
/// Use [`LayerProviderWithOptions`] to configure the root toast presentation.
#[component]
pub fn LayerProvider(children: Element, #[props(default)] inset: Option<LayerInset>) -> Element {
    render_provider(children, inset, LayerToastConfig::default())
}

/// Configures the outer provider's toast viewport without changing LayerProviderProps.
/// Nested providers may replace their subtree inset but never configure a second
/// toast host or override the outer host's presentation.
#[component]
pub fn LayerProviderWithOptions(
    children: Element,
    #[props(default)] inset: Option<LayerInset>,
    #[props(default, into)] toast: LayerToastConfig,
) -> Element {
    render_provider(children, inset, toast)
}

// Share the existing provider scope rather than inserting a wrapper provider:
// old callers keep their props shape and application subtree/queue lifetime.
fn render_provider(
    children: Element,
    inset: Option<LayerInset>,
    toast: LayerToastConfig,
) -> Element {
    // Capture the parent before this scope installs its own context.
    let parent = use_hook(try_consume_context::<LayerContext>);
    let inherited = parent.and_then(|ctx| ctx.0.read().clone());
    let inset = inset.or(inherited);
    let mut ctx = use_context_provider(|| LayerContext(Signal::new(inset.clone())));
    if *ctx.0.peek() != inset {
        ctx.0.set(inset);
    }
    if parent.is_some() {
        children
    } else {
        rsx! { ToastHostOutlet { toast, {children} } }
    }
}

fn consume_inset() -> Option<LayerInset> {
    try_consume_context::<LayerContext>().and_then(|ctx| ctx.0.read().clone())
}

pub(crate) fn layer_inset_style() -> Option<String> {
    let inset = consume_inset()?;
    let style: String = [
        ("block-start", inset.block_start),
        ("block-end", inset.block_end),
        ("inline-start", inset.inline_start),
        ("inline-end", inset.inline_end),
    ]
    .into_iter()
    .filter_map(|(edge, value)| {
        let value = value?.as_css().ok()?;
        Some(format!("--_astryx-layer-inset-{edge}:{value};"))
    })
    .collect();
    // Keep empty overrides in context, but do not activate consumer inset
    // rules when there is no edge to serialize.
    (!style.is_empty()).then_some(style)
}
