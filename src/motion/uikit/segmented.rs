//! Pinned `motion/uikit/segmented.ts` selection and lift measurements.

use std::cell::OnceCell;

use web_sys::js_sys::{Array, Object};

use super::super::role_value::browser::{record, spring_object};
use super::super::roles::{RegisterOptions, RegistryError, with_roles};
use super::super::spring::SpringDescription;

thread_local! {
    static TABLE: OnceCell<Object> = const { OnceCell::new() };
}

pub(crate) fn segmented_control() -> Result<Object, RegistryError> {
    TABLE.with(|cell| {
        if let Some(table) = cell.get() {
            return Ok(table.clone());
        }
        let selection = spring_object(SpringDescription::Response {
            response: 0.4,
            damping_ratio: 0.85,
        })?;
        let lift = spring_object(SpringDescription::Response {
            response: 0.25,
            damping_ratio: 1.0,
        })?;
        let table = record([
            ("selectionSpring", selection.into()),
            ("dragOvershoot", 11.0.into()),
            ("liftGrowth", Array::of2(&24.0.into(), &16.0.into()).into()),
            ("lift", lift.into()),
        ])?;
        let _ = cell.set(table.clone());
        Ok(table)
    })
}

pub(crate) fn register_segmented_table() -> Result<(), RegistryError> {
    let table = segmented_control()?;
    with_roles(|registry| {
        registry.register_motion_table(
            "segmented",
            &table,
            &RegisterOptions {
                roles: &["selectionSpring", "lift"],
                ..RegisterOptions::default()
            },
        )
    })
}
