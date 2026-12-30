//! Stable browser identity for the measured switch table and its seven roles.

use std::cell::OnceCell;

use wasm_bindgen::JsValue;
use web_sys::js_sys::{Array, Object};

use super::super::super::role_value::browser::{get, record, spring_object};
use super::super::super::roles::{RegisterOptions, RegistryError, with_roles};
use super::super::super::spring::SpringDescription;
use super::super::springs::springs;
use super::{
    LIFTED_THUMB_SIZE, MINIMUM_LIFT_MS, RUBBER_BAND_COEFFICIENT, RUBBER_BAND_DIMENSION, THUMB_SIZE,
    TRACK_SIZE,
};

const ROLE_NAMES: &[&str] = &[
    "lift",
    "settle",
    "travel",
    "tracking",
    "wellOn",
    "wellOff",
    "minimumLiftMs",
];

thread_local! {
    static TABLE: OnceCell<Object> = const { OnceCell::new() };
}

fn response(response: f64, damping_ratio: f64) -> Result<Object, RegistryError> {
    Ok(spring_object(SpringDescription::Response {
        response,
        damping_ratio,
    })?)
}

fn physics(stiffness: f64, damping: f64) -> Result<Object, RegistryError> {
    Ok(spring_object(SpringDescription::Physics {
        mass: Some(1.0),
        stiffness,
        damping,
        allow_overdamping: false,
    })?)
}

fn numbers<const N: usize>(values: [f64; N]) -> Array {
    values.into_iter().map(JsValue::from_f64).collect()
}

pub(crate) fn switch_control() -> Result<Object, RegistryError> {
    TABLE.with(|cell| {
        if let Some(table) = cell.get() {
            return Ok(table.clone());
        }
        // Reuse the springs owner's leaf, just as SWITCH_THUMB_MOVE_SPRING is
        // shared by the two upstream tables; do not duplicate its measured row.
        let travel = get(springs()?.as_ref(), "switchThumbMove")?;
        let table = record([
            ("trackSize", numbers(TRACK_SIZE).into()),
            ("thumbSize", numbers(THUMB_SIZE).into()),
            ("liftedThumbSize", numbers(LIFTED_THUMB_SIZE).into()),
            ("lift", response(0.23, 0.55)?.into()),
            ("settle", response(0.5, 0.7)?.into()),
            ("minimumLiftMs", MINIMUM_LIFT_MS.into()),
            ("travel", travel),
            ("tracking", response(0.36, 1.0)?.into()),
            (
                "rubberBand",
                record([
                    ("coefficient", RUBBER_BAND_COEFFICIENT.into()),
                    ("dimension", RUBBER_BAND_DIMENSION.into()),
                ])?
                .into(),
            ),
            // Measurement only: the existing gesture controller owns flips.
            ("flipDistance", 26.0.into()),
            (
                "wellOn",
                physics(85.37720070146501, 18.47995678582231)?.into(),
            ),
            (
                "wellOff",
                physics(246.74011002723395, 31.41592653589793)?.into(),
            ),
            ("liftedShadow", numbers([7.0, 3.0, 0.12]).into()),
            ("haptic", "none".into()),
        ])?;
        let _ = cell.set(table.clone());
        Ok(table)
    })
}

/// Registration is explicit and idempotent; building the table does not register it.
pub(crate) fn register_switch_table() -> Result<(), RegistryError> {
    let table = switch_control()?;
    with_roles(|registry| {
        registry.register_motion_table(
            "switchControl",
            &table,
            &RegisterOptions {
                roles: ROLE_NAMES,
                ..RegisterOptions::default()
            },
        )
    })
}
