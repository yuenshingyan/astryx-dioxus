use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Function, JsString, Map, Object, Reflect, WeakMap, global};

use super::PlainDate;

const PROBE_DATE: PlainDate = PlainDate {
    year: 2000,
    month: 1,
    day: 1,
};

type CalendarSupport = Map<JsString, JsValue>;

thread_local! {
    // Key by constructor so installing another implementation invalidates old probes.
    static CALENDAR_SUPPORT: WeakMap<Function, CalendarSupport> = WeakMap::new_typed();
}

pub(crate) struct TemporalCalendar<'a> {
    constructor: Function,
    calendar: &'a str,
}

impl<'a> TemporalCalendar<'a> {
    pub(crate) fn new(calendar: &'a str) -> Option<Self> {
        let temporal = Reflect::get(global().as_ref(), &JsValue::from_str("Temporal")).ok()?;
        let constructor = Reflect::get(&temporal, &JsValue::from_str("PlainDate"))
            .ok()?
            .dyn_into()
            .ok()?;
        Some(Self {
            constructor,
            calendar,
        })
    }

    pub(crate) fn is_supported(&self) -> bool {
        let calendars = CALENDAR_SUPPORT.with(|cache| {
            cache.get_checked(&self.constructor).unwrap_or_else(|| {
                let calendars = Map::new_typed();
                cache.set(&self.constructor, &calendars);
                calendars
            })
        });
        let key = JsString::from(self.calendar);
        if let Some(is_supported) = calendars
            .get_checked(&key)
            .and_then(|value| value.as_bool())
        {
            return is_supported;
        }
        let is_supported = self.reference_date().is_some();
        calendars.set(&key, &JsValue::from_bool(is_supported));
        is_supported
    }

    pub(crate) fn reference_date(&self) -> Option<TemporalDate> {
        self.date(PROBE_DATE)
    }

    pub(crate) fn date(&self, iso: PlainDate) -> Option<TemporalDate> {
        let args = [
            JsValue::from(iso.year),
            JsValue::from(iso.month),
            JsValue::from(iso.day),
            JsValue::from_str(self.calendar),
        ];
        Reflect::construct(&self.constructor, &args.into_iter().collect::<Array>())
            .ok()
            .map(TemporalDate)
    }
}

pub(crate) struct TemporalDate(JsValue);

impl TemporalDate {
    pub(crate) fn with_fields(self, fields: &[(&str, i32)]) -> Option<Self> {
        self.apply("with", numeric_fields(fields)?.as_ref())
    }

    pub(crate) fn add_months(self, delta: i32) -> Option<Self> {
        self.apply("add", numeric_fields(&[("months", delta)])?.as_ref())
    }

    pub(crate) fn iso_date(&self) -> Option<PlainDate> {
        let iso = self.apply("withCalendar", &JsValue::from_str("iso8601"))?;
        let (year, month) = iso.year_month()?;
        let day = iso.day()?;
        (month <= 12 && day <= 31).then_some(PlainDate { year, month, day })
    }

    pub(crate) fn year_month(&self) -> Option<(i32, u8)> {
        let year = self.integer("year")?;
        let month = self.integer("month")?;
        (1..=13).contains(&month).then_some((year, month as u8))
    }

    pub(crate) fn days_in_month(&self) -> Option<u8> {
        let length = self.integer("daysInMonth")?;
        (1..=36).contains(&length).then_some(length as u8)
    }

    pub(crate) fn day(&self) -> Option<u8> {
        let day = self.integer("day")?;
        (1..=36).contains(&day).then_some(day as u8)
    }

    fn integer(&self, property: &str) -> Option<i32> {
        let value = Reflect::get(&self.0, &JsValue::from_str(property))
            .ok()?
            .as_f64()?;
        (f64::from(value as i32) == value).then_some(value as i32)
    }

    fn apply(&self, method: &str, argument: &JsValue) -> Option<Self> {
        let operation = Reflect::get(&self.0, &JsValue::from_str(method))
            .ok()?
            .dyn_into::<Function>()
            .ok()?;
        Reflect::apply(&operation, &self.0, &Array::of1(argument))
            .ok()
            .map(Self)
    }
}

fn numeric_fields(fields: &[(&str, i32)]) -> Option<Object> {
    let object = Object::new();
    for &(key, value) in fields {
        if !Reflect::set(&object, &JsValue::from_str(key), &JsValue::from(value)).ok()? {
            return None;
        }
    }
    Some(object)
}
