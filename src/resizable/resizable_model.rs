use std::error::Error;
use std::fmt::{Display, Formatter};
use std::str::FromStr;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::wasm_bindgen;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::{JsCast, JsValue};
#[cfg(target_arch = "wasm32")]
use web_sys::js_sys::{JSON, Object, Reflect, parse_float};
#[cfg(target_arch = "wasm32")]
use web_sys::{Element, Window, window};

use super::{ResizePercentLimit, ResizeSize};
#[cfg(target_arch = "wasm32")]
use crate::utils::shared_resize_observer::ResizeObserverEntry;

pub(super) const SERVER_BASIS: f64 = 1200.0;
pub(super) const DEFAULT_SIZE_FALLBACK: f64 = 250.0;
pub(super) const DEFAULT_MIN: f64 = 50.0;

#[cfg(target_arch = "wasm32")]
const STORAGE_KEY_PREFIX: &str = "astryx-resizable:";

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct PersistedState {
    pub(super) size: Option<f64>,
    pub(super) is_collapsed: Option<bool>,
}

#[cfg(any(target_arch = "wasm32", test))]
impl PersistedState {
    fn decode(value: &str) -> Option<Self> {
        let (size, collapse) = value.split_once('|')?;
        let size = if size.is_empty() {
            None
        } else {
            Some(size.parse::<f64>().ok().filter(|value| value.is_finite())?)
        };
        let is_collapsed = match collapse {
            "u" => None,
            "1" => Some(true),
            "0" => Some(false),
            _ => return None,
        };
        Some(Self { size, is_collapsed })
    }
}

#[cfg(target_arch = "wasm32")]
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Window, js_name = Window)]
    type StorageWindow;

    #[wasm_bindgen(method, getter, structural, catch, js_name = localStorage)]
    fn local_storage(this: &StorageWindow) -> Result<Option<ResizableStorage>, JsValue>;

    #[wasm_bindgen(js_name = Storage)]
    type ResizableStorage;

    #[wasm_bindgen(method, structural, catch, js_name = getItem)]
    fn get_item(this: &ResizableStorage, key: &str) -> Result<Option<String>, JsValue>;

    #[wasm_bindgen(method, structural, catch, js_name = setItem)]
    fn set_item(this: &ResizableStorage, key: &str, value: &str) -> Result<(), JsValue>;
}

#[cfg(target_arch = "wasm32")]
fn local_storage() -> Option<ResizableStorage> {
    window()?
        .unchecked_ref::<StorageWindow>()
        .local_storage()
        .ok()?
}

pub(super) fn load_persisted_state(key: &str) -> Option<PersistedState> {
    #[cfg(target_arch = "wasm32")]
    {
        let raw = local_storage()?
            .get_item(&format!("{STORAGE_KEY_PREFIX}{key}"))
            .ok()??;
        let saved = JSON::parse(&raw).ok()?;
        if let Some(size) = saved.as_f64() {
            if !size.is_finite() {
                return None;
            }
            // A legacy zero stores collapse but not an expanded size.
            return if size == 0.0 {
                PersistedState::decode("|1")
            } else {
                PersistedState::decode(&format!("{size}|u"))
            };
        }
        if !saved.is_object() {
            return None;
        }
        let size = Reflect::get(&saved, &"size".into())
            .ok()?
            .as_f64()
            .filter(|size| size.is_finite() && *size > 0.0);
        let is_collapsed =
            Reflect::get(&saved, &"isCollapsed".into()).ok()?.as_bool() == Some(true);
        match (size, is_collapsed) {
            (Some(size), true) => PersistedState::decode(&format!("{size}|1")),
            (Some(size), false) => PersistedState::decode(&format!("{size}|0")),
            (None, true) => PersistedState::decode("|1"),
            (None, false) => None,
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = key;
        None
    }
}

pub(super) fn persist_state(key: &str, size: f64, is_collapsed: bool) {
    #[cfg(target_arch = "wasm32")]
    if let Some(storage) = local_storage() {
        let record = Object::new();
        if matches!(
            Reflect::set(&record, &"size".into(), &size.into()),
            Ok(true)
        ) && matches!(
            Reflect::set(&record, &"isCollapsed".into(), &is_collapsed.into()),
            Ok(true)
        ) && let Ok(json) = JSON::stringify(&record)
        {
            let _ = storage.set_item(&format!("{STORAGE_KEY_PREFIX}{key}"), &String::from(json));
        }
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = (key, size, is_collapsed);
}

/// Native entries use logical axes. The registration read deliberately uses
/// physical client dimensions minus padding, matching the source fallback.
#[cfg(target_arch = "wasm32")]
pub(super) fn measure_content_box(
    view: &Window,
    element: &Element,
    is_vertical: bool,
    entry: Option<&ResizeObserverEntry>,
) -> Option<f64> {
    if let Some(entry) = entry
        && let Ok(boxes) = Reflect::get(entry.as_ref(), &"contentBoxSize".into())
        && let Ok(first) = Reflect::get(&boxes, &0.into())
        && first.is_truthy()
    {
        let axis = if is_vertical {
            "blockSize"
        } else {
            "inlineSize"
        };
        return Reflect::get(&first, &axis.into()).ok()?.as_f64();
    }
    let style = view.get_computed_style(element).ok()??;
    let (client, start, end) = if is_vertical {
        (element.client_height(), "padding-top", "padding-bottom")
    } else {
        (element.client_width(), "padding-left", "padding-right")
    };
    let start = parse_float(&style.get_property_value(start).ok()?);
    let end = parse_float(&style.get_property_value(end).ok()?);
    let extent = f64::from(client) - start - end;
    extent.is_finite().then_some(extent)
}

/// Why an atomic Resizable measurement could not be parsed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParseResizeSizeError {
    /// The input is not an exact decimal followed by `px` or `%`.
    InvalidSyntax,
    /// The measurement is not finite and nonnegative.
    InvalidNumber,
    /// The percentage exceeds one hundred.
    PercentageOutOfRange,
}

impl Display for ParseResizeSizeError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::InvalidSyntax => "Resize size must be an exact decimal followed by px or %",
            Self::InvalidNumber => "Resize size must be finite and nonnegative",
            Self::PercentageOutOfRange => "Resize percentage must be between zero and one hundred",
        })
    }
}

impl Error for ParseResizeSizeError {}

fn is_valid_pixel(value: f64) -> bool {
    value.is_finite() && value >= 0.0
}

fn normalize_zero(value: f64) -> f64 {
    if value == 0.0 { 0.0 } else { value }
}

impl ResizeSize {
    pub(super) fn depends_on_basis(self) -> bool {
        matches!(self, Self::Percent(..)) && self.resolve(0.0).is_some()
    }

    pub(super) fn resolve(self, basis: f64) -> Option<f64> {
        match self {
            Self::Pixels(value) => is_valid_pixel(value).then_some(normalize_zero(value)),
            Self::Percent(value, limit) => {
                if !value.is_finite() || !(0.0..=100.0).contains(&value) || !is_valid_pixel(basis) {
                    return None;
                }
                let pixels = (value / 100.0 * basis).round();
                match limit {
                    Some(ResizePercentLimit::Floor(floor)) => {
                        is_valid_pixel(floor).then_some(pixels.max(floor))
                    }
                    Some(ResizePercentLimit::Ceiling(ceiling)) => {
                        is_valid_pixel(ceiling).then_some(pixels.min(ceiling))
                    }
                    None => Some(pixels),
                }
                .map(normalize_zero)
            }
        }
    }
}

impl From<f64> for ResizeSize {
    fn from(value: f64) -> Self {
        Self::Pixels(value)
    }
}

impl From<i32> for ResizeSize {
    fn from(value: i32) -> Self {
        Self::Pixels(f64::from(value))
    }
}

impl From<u32> for ResizeSize {
    fn from(value: u32) -> Self {
        Self::Pixels(f64::from(value))
    }
}

impl FromStr for ResizeSize {
    type Err = ParseResizeSizeError;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let (number, is_percentage) = if let Some(number) = input.strip_suffix("px") {
            (number, false)
        } else if let Some(number) = input.strip_suffix('%') {
            (number, true)
        } else {
            return Err(ParseResizeSizeError::InvalidSyntax);
        };
        let mut parts = number.split('.');
        let whole = parts.next().ok_or(ParseResizeSizeError::InvalidSyntax)?;
        let fraction = parts.next();
        let is_digits =
            |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
        if !is_digits(whole)
            || fraction.is_some_and(|part| !is_digits(part))
            || parts.next().is_some()
        {
            return Err(ParseResizeSizeError::InvalidSyntax);
        }
        let value = number
            .parse::<f64>()
            .map_err(|_| ParseResizeSizeError::InvalidNumber)?;
        if !is_valid_pixel(value) {
            return Err(ParseResizeSizeError::InvalidNumber);
        }
        if is_percentage {
            if value > 100.0 {
                return Err(ParseResizeSizeError::PercentageOutOfRange);
            }
            Ok(Self::Percent(value, None))
        } else {
            Ok(Self::Pixels(value))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PersistedState;
    use crate::resizable::utils::{ResizePercentLimit, ResizeSize, percent, pixel};

    #[test]
    fn storage_bridge_decodes_legacy_and_current_state() {
        assert_eq!(
            PersistedState::decode("320|u"),
            Some(PersistedState {
                size: Some(320.0),
                is_collapsed: None
            })
        );
        assert_eq!(
            PersistedState::decode("|1"),
            Some(PersistedState {
                size: None,
                is_collapsed: Some(true)
            })
        );
        assert_eq!(
            PersistedState::decode("280|0"),
            Some(PersistedState {
                size: Some(280.0),
                is_collapsed: Some(false)
            })
        );
        for invalid in ["bad", "NaN|1", "Infinity|0", "1|bad", "1|0|1"] {
            assert_eq!(PersistedState::decode(invalid), None);
        }
    }

    #[test]
    fn required_single_percentage_limit_resolves_floor_or_ceiling() {
        let floor = percent(40.0, ResizePercentLimit::Floor(333.0));
        let ceiling = percent(10.0, ResizePercentLimit::Ceiling(400.0));
        assert_eq!(floor.resolve(500.0), Some(333.0));
        assert_eq!(floor.resolve(1000.0), Some(400.0));
        assert_eq!(ceiling.resolve(1000.0), Some(100.0));
        assert_eq!(ceiling.resolve(5000.0), Some(400.0));
        assert_eq!(
            "40%".parse::<ResizeSize>().unwrap().resolve(500.0),
            Some(200.0)
        );
    }

    #[test]
    fn structured_sizes_validate_external_values() {
        assert_eq!(pixel(-1.0).resolve(500.0), None);
        assert_eq!(pixel(f64::NAN).resolve(500.0), None);
        assert_eq!(
            percent(101.0, ResizePercentLimit::Floor(10.0)).resolve(500.0),
            None
        );
        assert_eq!(
            percent(40.0, ResizePercentLimit::Ceiling(-1.0)).resolve(500.0),
            None
        );
    }
}
