pub use component::{
    Lightbox, LightboxItem, LightboxMedia, LightboxMediaType, LightboxProps, LightboxSource,
    LightboxWithOptions, LightboxWithOptionsProps,
};

pub use use_lightbox::{LightboxTriggerProps, UseLightbox, UseLightboxOptions, use_lightbox};

mod component;
mod use_lightbox;
#[cfg(target_arch = "wasm32")]
mod use_zoom_core;
mod use_zoom_stage;
#[cfg(any(target_arch = "wasm32", test))]
mod zoom_stage;
