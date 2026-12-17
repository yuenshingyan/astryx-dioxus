#[path = "icon.rs"]
mod component;
mod default_icons;
pub(crate) mod global_icon_registry;
mod icon_default_size_context;
mod icon_size;
mod svg_ref;
mod use_icon;

pub use global_icon_registry::{
    IconEntry, IconFactory, IconRequest, InvalidIconName, get_extended_icon, register_icons,
};

pub(crate) use component::render_icon;
pub use component::{Icon, IconSource};
pub use icon_default_size_context::{
    IconDefaultSizeContext, IconDefaultSizeProvider, use_icon_size,
};
pub use icon_size::IconSize;
pub use use_icon::use_icon;
