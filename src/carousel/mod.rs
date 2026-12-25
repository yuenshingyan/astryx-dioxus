pub use component::{
    Carousel, CarouselProps, CarouselSlide, CarouselWithControls, CarouselWithSnapPaging,
};
pub use handle::CarouselHandle;

#[cfg(target_arch = "wasm32")]
mod browser;
mod component;
mod handle;
