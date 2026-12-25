pub use component::{SegmentedControl, SegmentedControlLayout, SegmentedControlProps};
pub use segmented_control_item::{SegmentedControlItem, SegmentedControlItemProps};

#[cfg(target_arch = "wasm32")]
mod browser;
mod component;
mod segmented_control_context;
mod segmented_control_item;
#[cfg(target_arch = "wasm32")]
mod use_segmented_selection_motion;
