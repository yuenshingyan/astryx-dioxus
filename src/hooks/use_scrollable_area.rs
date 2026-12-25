#[cfg(target_arch = "wasm32")]
use std::{cell::RefCell, rc::Rc};

use dioxus::prelude::*;
#[cfg(target_arch = "wasm32")]
use web_sys::Element;

#[cfg(target_arch = "wasm32")]
use self::browser::{Controller, Integration};
#[cfg(target_arch = "wasm32")]
use crate::ScrollAxis;

#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(any(target_arch = "wasm32", test))]
mod geometry;
mod standalone;

pub use standalone::{
    ScrollAxisState, ScrollKeyboardAccess, ScrollableAreaState, UseScrollableArea,
    UseScrollableAreaOptions, use_scrollable_area as use_standalone_scrollable_area,
};

#[cfg(target_arch = "wasm32")]
#[derive(Clone, PartialEq)]
struct Config {
    axis: ScrollAxis,
    has_sticky_boundary: bool,
    should_contain: bool,
    label: Option<String>,
    should_delegate: bool,
}

pub(crate) fn use_scrollable_area(
    id: String,
    config: (&'static str, bool, bool),
) -> EventHandler<MountedEvent> {
    use_scrollable_area_controller(id, config, None)
}

pub(crate) fn use_named_scrollable_area(
    id: String,
    config: (&'static str, bool, bool),
    label: String,
) -> EventHandler<MountedEvent> {
    use_scrollable_area_controller(id, config, Some(label))
}

#[cfg(target_arch = "wasm32")]
fn use_scrollable_area_controller(
    id: String,
    (axis, has_sticky_boundary, should_contain): (&'static str, bool, bool),
    label: Option<String>,
) -> EventHandler<MountedEvent> {
    let config = Config {
        axis: match axis {
            "inline" => ScrollAxis::Inline,
            "block" => ScrollAxis::Block,
            _ => ScrollAxis::Both,
        },
        has_sticky_boundary,
        should_contain,
        label,
        should_delegate: false,
    };
    let controller = use_hook(|| Rc::new(RefCell::new(None::<Controller>)));
    let updates = controller.clone();
    use_effect(use_reactive(&config, move |config| {
        if let Some(controller) = updates.borrow().as_ref() {
            controller.update(config);
        }
    }));
    let binding = controller.clone();
    use_drop(move || {
        binding.borrow_mut().take();
    });
    use_callback(move |event: MountedEvent| {
        let data = event.data();
        if let Some(viewport) = data.downcast::<Element>()
            && viewport
                .get_attribute("data-astryx-scroll-viewport")
                .as_deref()
                == Some(id.as_str())
        {
            controller.borrow_mut().take();
            *controller.borrow_mut() =
                Controller::attach(viewport, &id, config.clone(), Integration::Component);
        }
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn use_scrollable_area_controller(
    _id: String,
    _config: (&'static str, bool, bool),
    _label: Option<String>,
) -> EventHandler<MountedEvent> {
    use_callback(|_| {})
}
