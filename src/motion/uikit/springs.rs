//! Measured UIKit and SwiftUI interaction springs. Keep each row in its source form.

use std::cell::OnceCell;

use wasm_bindgen::JsValue;
use web_sys::js_sys::Object;

use super::super::resolve_motion::resolve_spring;
use super::super::role_value::browser::{get, record, spring_object};
use super::super::roles::{RegisterOptions, RegistryError, with_roles};
use super::super::spring::{Spring, SpringDescription};

const fn duration(duration: f64, bounce: f64) -> SpringDescription {
    SpringDescription::DurationBounce { duration, bounce }
}

const fn response(response: f64, damping_ratio: f64) -> SpringDescription {
    SpringDescription::Response {
        response,
        damping_ratio,
    }
}

const fn physics(mass: f64, stiffness: f64, damping: f64) -> SpringDescription {
    SpringDescription::Physics {
        mass: Some(mass),
        stiffness,
        damping,
        allow_overdamping: false,
    }
}

const STATE_CHANGE_RESPONSE: f64 = 0.55;
const STATE_CHANGE_DAMPING_RATIO: f64 = 1.0;
const STATE_CHANGE_SPRING: SpringDescription =
    response(STATE_CHANGE_RESPONSE, STATE_CHANGE_DAMPING_RATIO);

// SwiftUI presets come first, followed by the UIKit measurements. Equal
// descriptions (e.g. sheetPresent and viewChange) still produce distinct leaves.
const ROWS: &[(&str, SpringDescription)] = &[
    ("settle", duration(0.5, 0.0)),
    ("quickChange", duration(0.5, 0.15)),
    ("emphasis", duration(0.5, 0.3)),
    ("fingerTracking", response(0.15, 0.86)),
    ("stateChange", STATE_CHANGE_SPRING),
    ("directChange", response(0.5, 0.825)),
    ("timedChange", duration(0.5, 0.0)),
    ("viewChange", physics(3.0, 1000.0, 500.0)),
    ("navigationPush", response(0.3, 1.0)),
    ("navigationPop", response(0.3, 1.0)),
    ("navigationInteractivePopFinish", response(0.3, 0.85)),
    ("navigationBarElements", duration(0.6, 0.0)),
    ("sheetPresent", physics(3.0, 1000.0, 500.0)),
    ("sheetDismiss", physics(3.0, 1000.0, 500.0)),
    ("sheetDetent", response(0.3441442326, 1.0)),
    ("sheetReleaseFast", response(0.3441442326, 0.8)),
    ("sheetDismissSwipe", response(0.3441442326, 0.8)),
    ("alertPresent", physics(1.0, 522.35, 45.71)),
    ("alertDismiss", physics(1.0, 522.35, 45.71)),
    ("actionSheetPresent", physics(1.0, 522.35, 45.71)),
    ("actionSheetDismiss", physics(1.0, 522.35, 45.71)),
    ("menuOpen", response(0.32, 0.8)),
    ("menuClose", response(0.35, 0.85)),
    ("subMenuOpen", response(0.4, 0.85)),
    ("subMenuBack", response(0.4, 1.0)),
    ("contextMenuLift", response(0.32, 0.8)),
    ("contextMenuDismiss", response(0.35, 0.85)),
    ("contextMenuMorph", response(0.3, 0.8)),
    ("menuReducedMotion", response(0.4, 1.0)),
    ("switchThumbMove", response(0.3, 1.0)),
    ("keyboard", physics(1.0, 555.0265, 47.118)),
    // The default UIKit spring is the source's guess for banners (M-T1).
    ("banner", physics(3.0, 1000.0, 500.0)),
    ("sliderRelease", response(0.4, 1.0)),
    ("sliderLift", response(0.215, 0.6)),
    ("sliderDrop", response(0.5, 0.7)),
];

const ROLE_NAMES: &[&str] = &[
    "fingerTracking",
    "emphasis",
    "settle",
    "quickChange",
    "viewChange",
    "timedChange",
    "stateChange",
    "directChange",
    "menuOpen",
    "menuClose",
    "subMenuOpen",
    "subMenuBack",
    "sheetDismissSwipe",
    "contextMenuLift",
    "contextMenuDismiss",
    "contextMenuMorph",
    "sliderRelease",
    "sliderLift",
    "sliderDrop",
];

struct Tables {
    all: Object,
    roles: Object,
}

thread_local! {
    static TABLES: OnceCell<Tables> = const { OnceCell::new() };
}

fn tables() -> Result<(Object, Object), RegistryError> {
    TABLES.with(|tables| {
        if let Some(tables) = tables.get() {
            return Ok((tables.all.clone(), tables.roles.clone()));
        }
        let mut entries = Vec::with_capacity(ROWS.len());
        for &(name, description) in ROWS {
            let leaf = spring_object(description)?;
            if ROLE_NAMES.contains(&name) {
                with_roles(|roles| roles.register_spring_role(&format!("springs.{name}"), &leaf))?;
            }
            entries.push((name, JsValue::from(leaf)));
        }
        let all = record(entries)?;
        let mut entries = Vec::with_capacity(ROLE_NAMES.len());
        for &name in ROLE_NAMES {
            entries.push((name, get(all.as_ref(), name)?));
        }
        let roles = record(entries)?;
        let _ = tables.set(Tables {
            all: all.clone(),
            roles: roles.clone(),
        });
        Ok((all, roles))
    })
}

pub(crate) fn springs() -> Result<Object, RegistryError> {
    tables().map(|(all, _)| all)
}

pub(crate) fn register_springs_table() -> Result<(), RegistryError> {
    let (_, table) = tables()?;
    with_roles(|roles| {
        roles.register_motion_table(
            "springs",
            &table,
            &RegisterOptions {
                roles: ROLE_NAMES,
                ..RegisterOptions::default()
            },
        )
    })
}

/// Register and resolve the same state-change role used by the source factory.
pub(crate) fn state_change(tempo: f64) -> Result<Spring, JsValue> {
    register_springs_table().map_err(|error| JsValue::from_str(&error.to_string()))?;
    let table = springs().map_err(|error| JsValue::from_str(&error.to_string()))?;
    let role = get(table.as_ref(), "stateChange")?;
    resolve_spring(&role, || tempo).map_err(|error| JsValue::from_str(&error.to_string()))
}
