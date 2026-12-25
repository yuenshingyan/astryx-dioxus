//! UIKit press clocks and timing role registration.

use std::cell::OnceCell;

use wasm_bindgen::JsValue;
use web_sys::js_sys::Object;

use super::super::super::role_value::browser::{curve_array, record};
use super::super::super::roles::{RegisterOptions, RegistryError, RoleRegistry, with_roles};
use super::{MOVE_CURVE, REDUCED_MOTION_CROSS_FADE_MS};

thread_local! {
    static TIMING: TimingTable = TimingTable::default();
}

/// A separate instance supports an isolated registry without sharing its role records.
#[derive(Default)]
pub(crate) struct TimingTable {
    press: OnceCell<Object>,
    move_curve: OnceCell<JsValue>,
    fade: OnceCell<Object>,
    timing: OnceCell<Object>,
    fade_roles: OnceCell<Object>,
    legacy: OnceCell<Object>,
}

fn table(
    cell: &OnceCell<Object>,
    init: impl FnOnce() -> Result<Object, JsValue>,
) -> Result<Object, RegistryError> {
    if let Some(value) = cell.get() {
        return Ok(value.clone());
    }
    let value = init()?;
    let _ = cell.set(value.clone());
    Ok(value)
}

impl TimingTable {
    fn move_curve(&self) -> JsValue {
        self.move_curve
            .get_or_init(|| {
                let array = curve_array(MOVE_CURVE);
                Object::freeze(AsRef::<Object>::as_ref(&array)).into()
            })
            .clone()
    }

    pub(crate) fn press(&self) -> Result<Object, RegistryError> {
        table(&self.press, || {
            record([
                ("highlightInMs", 0.into()),
                ("flashMs", 100.into()),
                ("highlightOutMs", 200.into()),
                (
                    "highlightOutCurve",
                    curve_array([0.0, 0.0, 0.2, 1.0]).into(),
                ),
                ("scrollBrakeMs", 150.into()),
                ("buttonReleaseMs", 250.into()),
            ])
        })
    }

    pub(crate) fn reduced_motion_cross_fade(&self) -> Result<Object, RegistryError> {
        table(&self.fade, || {
            record([
                ("durationMs", REDUCED_MOTION_CROSS_FADE_MS.into()),
                ("curve", self.move_curve()),
            ])
        })
    }

    pub(crate) fn timing(&self) -> Result<Object, RegistryError> {
        let press = self.press()?;
        table(&self.timing, || {
            record([
                ("press", press.into()),
                (
                    "curves",
                    record([
                        ("viewChange", curve_array([0.25, 0.1, 0.25, 1.0]).into()),
                        ("move", self.move_curve()),
                        ("exit", curve_array([0.42, 0.0, 1.0, 1.0]).into()),
                        ("entrance", curve_array([0.0, 0.0, 0.58, 1.0]).into()),
                    ])?
                    .into(),
                ),
                ("navigationBarHideShowMs", 200.into()),
                ("keyboardNotificationMs", 383.3.into()),
                ("stateChangeMs", 250.into()),
                (
                    "reducedMotionCrossFadeMs",
                    REDUCED_MOTION_CROSS_FADE_MS.into(),
                ),
            ])
        })
    }

    fn legacy_timing(&self) -> Result<Object, RegistryError> {
        table(&self.legacy, || {
            let curves = Object::freeze(&record([("move", self.move_curve())])?);
            Ok(Object::freeze(&record([("curves", curves.into())])?))
        })
    }

    pub(crate) fn register_timing_table(
        &self,
        registry: &RoleRegistry,
    ) -> Result<(), RegistryError> {
        registry.register_motion_table(
            "timing",
            &self.timing()?,
            &RegisterOptions {
                exclude: &[
                    "press.scrollBrakeMs",
                    "reducedMotionCrossFadeMs",
                    "keyboardNotificationMs",
                ],
                roles: &[
                    "stateChangeMs",
                    "curves.viewChange",
                    "curves.exit",
                    "curves.entrance",
                    "curves.move",
                ],
                ..RegisterOptions::default()
            },
        )
    }

    pub(crate) fn register_reduced_motion_cross_fade(
        &self,
        registry: &RoleRegistry,
    ) -> Result<(), RegistryError> {
        let rows = table(&self.fade_roles, || {
            record([("curves", record([("move", self.move_curve())])?.into())])
        })?;
        registry.register_motion_table(
            "timing",
            &rows,
            &RegisterOptions {
                roles: &["curves.move"],
                ..RegisterOptions::default()
            },
        )
    }
}

pub(crate) fn legacy_timing() -> Result<Object, RegistryError> {
    TIMING.with(TimingTable::legacy_timing)
}

pub(crate) fn press() -> Result<Object, RegistryError> {
    TIMING.with(TimingTable::press)
}

pub(crate) fn reduced_motion_cross_fade() -> Result<Object, RegistryError> {
    TIMING.with(TimingTable::reduced_motion_cross_fade)
}

pub(crate) fn timing() -> Result<Object, RegistryError> {
    TIMING.with(TimingTable::timing)
}

pub(crate) fn register_timing_table() -> Result<(), RegistryError> {
    TIMING.with(|table| with_roles(|registry| table.register_timing_table(registry)))
}

pub(crate) fn register_reduced_motion_cross_fade() -> Result<(), RegistryError> {
    TIMING.with(|table| with_roles(|registry| table.register_reduced_motion_cross_fade(registry)))
}
