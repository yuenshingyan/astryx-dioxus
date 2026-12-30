//! Pinned `motion/uikit/zoomMedia.ts` photo-viewer measurements.

use std::cell::OnceCell;

use web_sys::js_sys::Object;

use super::super::role_value::browser::{record, spring_object};
use super::super::roles::{RegisterOptions, RegistryError, with_roles};
use super::super::spring::SpringDescription;

/// Photos' maximum zoom is six times one image pixel per device pixel.
pub(crate) const MAX_PIXEL_ZOOM_MULTIPLE: f64 = 6.0;

thread_local! {
    static TABLE: OnceCell<Object> = const { OnceCell::new() };
}

pub(crate) fn zoom_media() -> Result<Object, RegistryError> {
    TABLE.with(|cell| {
        if let Some(table) = cell.get() {
            return Ok(table.clone());
        }
        let position = spring_object(SpringDescription::Physics {
            mass: Some(1.0),
            stiffness: 918.09,
            damping: 60.6,
            allow_overdamping: false,
        })?;
        let size = spring_object(SpringDescription::Physics {
            mass: Some(1.0),
            stiffness: 947.14,
            damping: 61.55,
            allow_overdamping: false,
        })?;
        let dismiss = record([
            ("dismissPositionSpring", position.into()),
            ("dismissSizeSpring", size.into()),
        ])?;
        let table = record([("dismiss", dismiss.into())])?;
        let _ = cell.set(table.clone());
        Ok(table)
    })
}

pub(crate) fn register_zoom_media_table() -> Result<(), RegistryError> {
    let table = zoom_media()?;
    with_roles(|registry| {
        registry.register_motion_table(
            "zoomMedia",
            &table,
            &RegisterOptions {
                roles: &["dismiss.dismissPositionSpring", "dismiss.dismissSizeSpring"],
                ..RegisterOptions::default()
            },
        )
    })
}
