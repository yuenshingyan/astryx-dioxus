pub use component::{
    Slider, SliderMark, SliderOrientation, SliderProps, SliderRange, SliderRangeProps,
    SliderValueDisplay, SliderWithOptions, SliderWithOptionsProps,
};

#[cfg(target_arch = "wasm32")]
mod browser;
mod component;
