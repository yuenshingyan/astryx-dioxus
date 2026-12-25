#[cfg(target_arch = "wasm32")]
use std::rc::{Rc, Weak};

#[cfg(target_arch = "wasm32")]
use super::browser::{Controller, Direction};

/// Imperative navigation for a mounted [`CarouselWithControls`](crate::CarouselWithControls).
/// Queries read the live position of its browser scroller.
#[derive(Clone)]
pub struct CarouselHandle {
    #[cfg(target_arch = "wasm32")]
    controller: Weak<Controller>,
    #[cfg(not(target_arch = "wasm32"))]
    _browser_only: (),
}

impl CarouselHandle {
    #[cfg(target_arch = "wasm32")]
    pub(super) fn new(controller: &Rc<Controller>) -> Self {
        Self {
            controller: Rc::downgrade(controller),
        }
    }

    /// Scroll toward the inline end, wrapping if loop is enabled and at the end.
    pub fn scroll_next(&self) {
        #[cfg(target_arch = "wasm32")]
        if let Some(controller) = self.mounted() {
            controller.step(Direction::Next);
        }
    }

    /// Scroll toward the inline start, wrapping if loop is enabled and at the start.
    pub fn scroll_prev(&self) {
        #[cfg(target_arch = "wasm32")]
        if let Some(controller) = self.mounted() {
            controller.step(Direction::Previous);
        }
    }

    /// Align the zero-based slide index to the padded start edge, without scrolling ancestors.
    /// An index beyond the last slide targets the last slide.
    pub fn scroll_to(&self, index: usize) {
        #[cfg(target_arch = "wasm32")]
        if let Some(controller) = self.mounted() {
            controller.scroll_to(index);
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = index;
    }

    /// Whether the carousel can advance, including by wrapping. False after unmount.
    pub async fn can_scroll_next(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            self.mounted()
                .is_some_and(|controller| controller.can_scroll(Direction::Next))
        }
        #[cfg(not(target_arch = "wasm32"))]
        false
    }

    /// Whether the carousel can go back, including by wrapping. False after unmount.
    pub async fn can_scroll_prev(&self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            self.mounted()
                .is_some_and(|controller| controller.can_scroll(Direction::Previous))
        }
        #[cfg(not(target_arch = "wasm32"))]
        false
    }

    #[cfg(target_arch = "wasm32")]
    fn mounted(&self) -> Option<Rc<Controller>> {
        self.controller
            .upgrade()
            .filter(|controller| controller.is_connected())
    }
}
