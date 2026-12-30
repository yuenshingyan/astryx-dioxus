//! Astryx's internal registry. Leaf/group lookup is weak and identity based;
//! registration order follows the original object's own enumerable keys.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::fmt::{self, Display, Formatter};

use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Object, Reflect, WeakMap};

use super::role_value::browser::{get, is_curve, is_spring, object, record};
use super::role_value::{
    RoleKind, RoleValue, RoleValueError, has_unit_x, is_motion_role_id, is_word,
    motion_role_variable,
};
use super::spring::SpringDescription;

#[derive(Debug)]
pub(crate) enum RegistryError {
    TableId(String),
    Value(RoleValueError),
    Boundary(JsValue),
    ReadOnlyLeaf(String),
}

impl Display for RegistryError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::TableId(id) => write!(f, "motion table id \"{id}\" must be one camelCase word"),
            Self::Value(error) => Display::fmt(error, f),
            Self::Boundary(error) => write!(f, "motion table access failed: {error:?}"),
            Self::ReadOnlyLeaf(path) => write!(
                f,
                "motion table leaf \"{path}\" cannot be replaced with its own role identity"
            ),
        }
    }
}

impl std::error::Error for RegistryError {}

impl From<JsValue> for RegistryError {
    fn from(error: JsValue) -> Self {
        Self::Boundary(error)
    }
}

#[derive(Default)]
pub(crate) struct RegisterOptions<'a> {
    pub(crate) roles: &'a [&'a str],
    pub(crate) exclude: &'a [&'a str],
    pub(crate) rename: &'a [(&'a str, &'a str)],
}

pub(crate) struct RoleRegistry {
    roles_by_id: RefCell<BTreeMap<String, JsValue>>,
    tables_by_id: RefCell<BTreeMap<String, Object>>,
    role_id_of_path: RefCell<BTreeMap<String, String>>,
    role_of_leaf: WeakMap,
    path_of_group: WeakMap,
}

impl Default for RoleRegistry {
    fn default() -> Self {
        Self {
            roles_by_id: RefCell::default(),
            tables_by_id: RefCell::default(),
            role_id_of_path: RefCell::default(),
            role_of_leaf: WeakMap::new(),
            path_of_group: WeakMap::new(),
        }
    }
}

thread_local! {
    static ROLES: RoleRegistry = RoleRegistry::default();
}

pub(crate) fn with_roles<T>(run: impl FnOnce(&RoleRegistry) -> T) -> T {
    ROLES.with(run)
}

impl RoleRegistry {
    pub(crate) fn register_motion_table(
        &self,
        id: &str,
        table: &Object,
        options: &RegisterOptions<'_>,
    ) -> Result<(), RegistryError> {
        if !is_word(id) {
            return Err(RegistryError::TableId(id.to_owned()));
        }
        let old = self.tables_by_id.borrow().get(id).cloned();
        if old.is_some_and(|old| Object::is(old.as_ref(), table.as_ref())) {
            return Ok(());
        }
        self.tables_by_id
            .borrow_mut()
            .insert(id.to_owned(), table.clone());
        self.register_group(id, table, "", options)
    }

    fn register_group(
        &self,
        id: &str,
        group: &Object,
        prefix: &str,
        options: &RegisterOptions<'_>,
    ) -> Result<(), RegistryError> {
        let group_path = if prefix.is_empty() {
            id.to_owned()
        } else {
            format!("{id}.{prefix}")
        };
        self.path_of_group
            .set(group, &JsValue::from_str(&group_path));
        for entry in Object::entries(group).iter() {
            let entry: &Array = entry.unchecked_ref();
            let key = entry.get(0);
            let Some(name) = key.as_string() else {
                continue;
            };
            let mut value = entry.get(1);
            let relative = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}.{name}")
            };
            if options.exclude.contains(&relative.as_str()) {
                continue;
            }
            let kind = if is_spring(&value) {
                RoleKind::Spring
            } else if is_curve(&value) {
                RoleKind::Curve
            } else if value.as_f64().is_some() && name.ends_with("Ms") {
                RoleKind::Duration
            } else {
                if let Some(child) = object(&value).filter(|_| !Array::is_array(&value)) {
                    self.register_group(id, child, &relative, options)?;
                }
                continue;
            };
            let role_name = options
                .rename
                .iter()
                .find_map(|(path, alias)| (*path == relative).then_some(*alias))
                .unwrap_or(&relative);
            if !options.roles.contains(&role_name) {
                continue;
            }
            let path = format!("{id}.{relative}");
            let role_id = format!("{id}.{role_name}");
            if role_id != path {
                self.role_id_of_path
                    .borrow_mut()
                    .insert(path.clone(), role_id.clone());
            }
            if let Some(old) = self.motion_role_of(&value)
                && get(&old, "id")?.as_string().as_deref() != Some(&role_id)
            {
                value = if Array::is_array(&value) {
                    Object::freeze(Array::from(&value).unchecked_ref::<Object>()).into()
                } else {
                    let Some(old_leaf) = object(&value) else {
                        continue;
                    };
                    Object::freeze(&copy_record(old_leaf)?).into()
                };
                if !Reflect::set(group.as_ref(), &key, &value)? {
                    return Err(RegistryError::ReadOnlyLeaf(path));
                }
            }
            self.insert_role(&role_id, kind, &value)?;
        }
        Ok(())
    }

    fn insert_role(&self, id: &str, kind: RoleKind, leaf: &JsValue) -> Result<(), RegistryError> {
        let variable = motion_role_variable(id).map_err(RegistryError::Value)?;
        let role: JsValue = record([
            ("id", JsValue::from_str(id)),
            ("kind", JsValue::from_str(kind.as_str())),
            ("variable", JsValue::from_str(&variable)),
            ("value", leaf.clone()),
        ])?
        .into();
        self.roles_by_id
            .borrow_mut()
            .insert(id.to_owned(), role.clone());
        if let Some(leaf) = object(leaf) {
            self.role_of_leaf.set(leaf, &role);
        }
        Ok(())
    }

    pub(crate) fn register_spring_role(
        &self,
        id: &str,
        leaf: &Object,
    ) -> Result<Object, RegistryError> {
        if !is_motion_role_id(id) {
            return Err(RegistryError::Value(RoleValueError::InvalidId(
                id.to_owned(),
            )));
        }
        let old_id = self
            .motion_role_of(leaf.as_ref())
            .map(|role| get(&role, "id"))
            .transpose()?;
        if old_id.and_then(|id| id.as_string()).as_deref() != Some(id) {
            self.insert_role(id, RoleKind::Spring, leaf.as_ref())?;
        }
        Ok(leaf.clone())
    }

    pub(crate) fn motion_role_of(&self, leaf: &JsValue) -> Option<JsValue> {
        let role = self.role_of_leaf.get(object(leaf)?);
        (!role.is_undefined()).then_some(role)
    }

    pub(crate) fn motion_role_in(&self, group: &JsValue, key: &str) -> Option<JsValue> {
        let prefix = self.path_of_group.get(object(group)?).as_string()?;
        let path = format!("{prefix}.{key}");
        let aliases = self.role_id_of_path.borrow();
        self.motion_role(aliases.get(&path).unwrap_or(&path))
    }

    pub(crate) fn motion_role(&self, id: &str) -> Option<JsValue> {
        self.roles_by_id.borrow().get(id).cloned()
    }

    pub(crate) fn list_motion_roles(&self) -> Vec<JsValue> {
        let mut roles: Vec<_> = self.roles_by_id.borrow().values().cloned().collect();
        roles.sort_by_cached_key(|role| {
            get(role, "id")
                .ok()
                .and_then(|id| id.as_string())
                .unwrap_or_default()
        });
        roles
    }
}

fn copy_record(value: &Object) -> Result<Object, JsValue> {
    // A spread makes own data properties (even for __proto__), and includes symbols.
    let entries = Array::new();
    for key in Reflect::own_keys(value.as_ref())?.iter() {
        let descriptor = Object::get_own_property_descriptor(value, &key);
        if !descriptor.is_undefined() && get(&descriptor, "enumerable")?.is_truthy() {
            entries.push(Array::of2(&key, &Reflect::get(value.as_ref(), &key)?).as_ref());
        }
    }
    Object::from_entries(entries.as_ref())
}

fn css_number(text: &str) -> Option<f64> {
    let mut bytes = text.bytes().peekable();
    if bytes.peek() == Some(&b'-') {
        bytes.next();
    }
    let mut has_digits = false;
    while bytes.next_if(u8::is_ascii_digit).is_some() {
        has_digits = true;
    }
    if bytes.next_if_eq(&b'.').is_some() {
        while bytes.next_if(u8::is_ascii_digit).is_some() {
            has_digits = true;
        }
    }
    if !has_digits {
        return None;
    }
    if bytes.next_if_eq(&b'e').is_some() {
        bytes.next_if_eq(&b'-');
        bytes.next_if(u8::is_ascii_digit)?;
        while bytes.next_if(u8::is_ascii_digit).is_some() {}
    }
    if bytes.next().is_some() {
        return None;
    }
    text.parse().ok()
}

fn is_js_space(c: char) -> bool {
    matches!(c, '\u{9}'..='\u{d}' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
}

pub(crate) fn parse_motion_role_value(kind: RoleKind, text: &str) -> Option<RoleValue> {
    let value = text.trim_matches(is_js_space);
    match kind {
        RoleKind::Spring => {
            let (duration, bounce) = value.split_once(is_js_space)?;
            let duration = css_number(duration.strip_suffix('s')?)?;
            let bounce = css_number(bounce.trim_start_matches(is_js_space))?;
            (duration > 0.0 && bounce > -1.0 && bounce < 1.0).then_some(RoleValue::Spring(
                SpringDescription::DurationBounce { duration, bounce },
            ))
        }
        RoleKind::Duration => {
            let ms = if let Some(text) = value.strip_suffix("ms") {
                css_number(text)?
            } else {
                css_number(value.strip_suffix('s')?)? * 1000.0
            };
            (ms >= 0.0).then_some(RoleValue::Duration(ms))
        }
        RoleKind::Curve => {
            // Role values accept the explicit four-point form, not CSS keywords.
            value.strip_prefix("cubic-bezier(")?;
            parse_css_easing(value).map(RoleValue::Curve)
        }
    }
}

pub(crate) fn parse_css_easing(text: &str) -> Option<[f64; 4]> {
    Some(match text.trim_matches(is_js_space) {
        "linear" => [0.0, 0.0, 1.0, 1.0],
        "ease" => [0.25, 0.1, 0.25, 1.0],
        "ease-in" => [0.42, 0.0, 1.0, 1.0],
        "ease-out" => [0.0, 0.0, 0.58, 1.0],
        "ease-in-out" => [0.42, 0.0, 0.58, 1.0],
        _ => {
            let mut points = text
                .trim_matches(is_js_space)
                .strip_prefix("cubic-bezier(")?
                .strip_suffix(')')?
                .split(',');
            let mut number = || css_number(points.next()?.trim_matches(is_js_space));
            let curve = [number()?, number()?, number()?, number()?];
            if points.next().is_some() || !has_unit_x(curve) {
                return None;
            }
            curve
        }
    })
}
