use dioxus::prelude::*;

/// Imperative navigation for a mounted [`CarouselWithControls`](crate::CarouselWithControls).
/// Queries read the live scroll position through the document renderer.
#[derive(Clone)]
pub struct CarouselHandle {
    id: String,
    controller: Signal<Option<document::Eval>>,
}

enum Request {
    Next,
    Previous,
    To(usize),
    CanNext,
    CanPrevious,
}

impl CarouselHandle {
    pub(super) fn new(id: String, controller: Signal<Option<document::Eval>>) -> Self {
        Self { id, controller }
    }

    /// Scroll toward the inline end, wrapping if loop is enabled and at the end.
    pub fn scroll_next(&self) {
        let _ = self.request(Request::Next);
    }

    /// Scroll toward the inline start, wrapping if loop is enabled and at the start.
    pub fn scroll_prev(&self) {
        let _ = self.request(Request::Previous);
    }

    /// Align the zero-based slide index to the padded start edge, without scrolling ancestors.
    /// An index beyond the last slide targets the last slide.
    pub fn scroll_to(&self, index: usize) {
        let _ = self.request(Request::To(index));
    }

    /// Whether the carousel can advance, including by wrapping. False after unmount.
    pub async fn can_scroll_next(&self) -> bool {
        self.can_scroll(Request::CanNext).await
    }

    /// Whether the carousel can go back, including by wrapping. False after unmount.
    pub async fn can_scroll_prev(&self) -> bool {
        self.can_scroll(Request::CanPrevious).await
    }

    async fn can_scroll(&self, request: Request) -> bool {
        match self.request(request) {
            Some(eval) => eval.join::<bool>().await.unwrap_or(false),
            None => false,
        }
    }

    fn request(&self, request: Request) -> Option<document::Eval> {
        if !self.controller.try_peek().is_ok_and(|eval| eval.is_some()) {
            return None;
        }
        let (action, index) = match request {
            Request::Next => ("next", None),
            Request::Previous => ("previous", None),
            Request::To(index) => ("to", Some(index)),
            Request::CanNext => ("can-next", None),
            Request::CanPrevious => ("can-previous", None),
        };
        let eval = document::eval(include_str!("carousel_request.js"));
        eval.send((&self.id, action, index)).ok()?;
        Some(eval)
    }
}
