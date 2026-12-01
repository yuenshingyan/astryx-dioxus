use dioxus::prelude::*;

pub(crate) const SNAP_PAGING_MODULE: Asset = asset!("/src/utils/use_snap_paging.js");

/// Distance a single Carousel flick can page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SnapPages {
    /// Move about one viewport, to the closest item-start stop in that direction.
    #[default]
    View,
    /// Move to the adjacent item-start stop.
    Item,
}

impl SnapPages {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::View => "view",
            Self::Item => "item",
        }
    }
}

/// Configuration for [`use_snap_paging`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SnapPagingOptions {
    /// Distance per flick. Changes take effect on the next gesture.
    pub pages: SnapPages,
}

/// Stable, component-owned paging capability for `CarouselWithSnapPaging::has_snap`.
#[derive(Clone, Copy, PartialEq)]
pub struct SnapPaging {
    pages: Signal<SnapPages>,
}

impl SnapPaging {
    pub(crate) fn pages(self) -> SnapPages {
        (self.pages)()
    }
}

/// Opt into one-view or one-item flicks on the Carousel's native snap stops.
///
/// Pass the returned value to [`CarouselWithSnapPaging`](crate::CarouselWithSnapPaging)
/// as `has_snap`. It stays equal across renders; update `options` to change the
/// mode without reattaching. For quickly scanned rows, use ordinary native snap.
pub fn use_snap_paging(options: SnapPagingOptions) -> SnapPaging {
    let pages = options.pages;
    let mut current = use_signal(|| pages);
    use_effect(use_reactive((&pages,), move |(pages,)| {
        let has_changed = *current.peek() != pages;
        if has_changed {
            current.set(pages);
        }
    }));
    SnapPaging { pages: current }
}
