//! Browser representation of the scroll table, with stable group and leaf identities.

use std::cell::OnceCell;

use web_sys::js_sys::Object;

use super::super::super::role_value::browser::{record, spring_object};
use super::super::super::roles::{RegisterOptions, RegistryError, with_roles};
use super::super::super::spring::SpringDescription;
use super::DELAYS_CONTENT_TOUCHES_MS;
use super::constants::{
    BOUNCE, FAST_DECELERATION_RATE, NORMAL_DECELERATION_RATE, RUBBER_BAND_COEFFICIENT,
    SCROLL_TO_TOP_RATE,
};

thread_local! {
    static SCROLL: OnceCell<Object> = const { OnceCell::new() };
}

pub(crate) fn scroll() -> Result<Object, RegistryError> {
    SCROLL.with(|cell| {
        if let Some(table) = cell.get() {
            return Ok(table.clone());
        }
        let table = record([
            (
                "decelerationRate",
                record([
                    ("normal", NORMAL_DECELERATION_RATE.into()),
                    ("fast", FAST_DECELERATION_RATE.into()),
                ])?
                .into(),
            ),
            (
                "rubberBand",
                record([("coefficient", RUBBER_BAND_COEFFICIENT.into())])?.into(),
            ),
            (
                "bounce",
                spring_object(SpringDescription::DurationBounce {
                    duration: BOUNCE.0,
                    bounce: BOUNCE.1,
                })?
                .into(),
            ),
            ("delaysContentTouchesMs", DELAYS_CONTENT_TOUCHES_MS.into()),
            ("scrollToTopRate", SCROLL_TO_TOP_RATE.into()),
        ])?;
        let _ = cell.set(table.clone());
        Ok(table)
    })
}

pub(crate) fn register_scroll_table() -> Result<(), RegistryError> {
    let table = scroll()?;
    with_roles(|roles| {
        roles.register_motion_table(
            "scroll",
            &table,
            &RegisterOptions {
                exclude: &["delaysContentTouchesMs"],
                ..RegisterOptions::default()
            },
        )
    })
}
