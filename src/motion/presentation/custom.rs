//! A typed CSS custom property can take the translate channel's x curve.

use wasm_bindgen::JsValue;
use web_sys::js_sys::{Object, Reflect, global};

use super::{field, method, rounded};

#[derive(Clone, Copy)]
pub(crate) enum CustomSyntax {
    Number,
    Length,
}

pub(crate) struct CustomChannel {
    pub(crate) property: CustomProperty,
    pub(crate) companion: Option<Companion>,
}

pub(crate) struct CustomProperty {
    pub(crate) name: String,
    pub(crate) syntax: CustomSyntax,
}

pub(crate) struct Companion {
    pub(crate) property: CustomProperty,
    pub(crate) map: Box<dyn Fn(f64) -> f64>,
}

impl CustomProperty {
    pub(super) fn text(&self, value: f64) -> String {
        match self.syntax {
            CustomSyntax::Number => rounded(value, 100_000.0).to_string(),
            CustomSyntax::Length => format!("{}px", rounded(value, 1000.0)),
        }
    }

    fn register(&self) -> Result<(), JsValue> {
        let css = Reflect::get(&global(), &JsValue::from_str("CSS"))?;
        let Ok(register) = method(&css, "registerProperty") else {
            return Ok(());
        };
        let definition = Object::new();
        let syntax = match self.syntax {
            CustomSyntax::Number => "<number>",
            CustomSyntax::Length => "<length>",
        };
        field(&definition, "name", &JsValue::from_str(&self.name))?;
        field(&definition, "syntax", &JsValue::from_str(syntax))?;
        field(&definition, "inherits", &JsValue::TRUE)?;
        field(
            &definition,
            "initialValue",
            &JsValue::from_str(&self.text(0.0)),
        )?;
        match register.call1(&css, &definition) {
            Ok(_) => Ok(()),
            Err(error)
                if Reflect::get(&error, &JsValue::from_str("name"))
                    .ok()
                    .and_then(|name| name.as_string())
                    .as_deref()
                    == Some("InvalidModificationError") =>
            {
                Ok(())
            }
            Err(error) => Err(error),
        }
    }
}

impl CustomChannel {
    pub(crate) fn register(&self) -> Result<(), JsValue> {
        self.property.register()?;
        if let Some(companion) = &self.companion {
            companion.property.register()?;
        }
        Ok(())
    }
}
