#[path = "link.rs"]
mod component;
mod compute_target_and_rel;
mod link_context;
mod link_provider;
mod types;
mod use_link_component;
mod use_linkify;

pub use component::{Link, LinkDownload};
pub(crate) use compute_target_and_rel::compute_target_and_rel;
pub use link_provider::{ButtonLinkProvider, LinkProvider};
pub(crate) use types::is_to;
pub use types::{
    LinkComponentType, LinkRenderProps, LinkRouterDestination, LinkRouterDestinationValue,
};
pub use use_link_component::{LinkComponent, use_link_component, use_safe_link_component};
pub(crate) use use_link_component::{
    has_safe_destinations, prepare_native_link, render_checked_link, render_navigation_anchor,
    render_navigation_anchor_with_click,
};
#[cfg(target_arch = "wasm32")]
pub use use_linkify::LinkifyRegexError;
pub use use_linkify::{
    LinkifyCaptures, LinkifyError, LinkifyMatch, LinkifyNode, LinkifyPattern, UseLinkifyOptions,
    linkify, use_linkify,
};
