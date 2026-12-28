//! Root lifecycle from Theme.tsx at 476a3153417dbf75c565f7df05b0784e94ddd59e.

use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::{HtmlElement, window};

use super::{ThemeMode, ThemeNestingContext};
use crate::private_attributes::reduced_motion::set_root_reduced_motion_mark;
use crate::theme::theme_motion::REDUCED_MOTION_PROPERTY;
use crate::utils::dev_warning::dev_error;

const MODE_ATTRIBUTE: &str = "data-theme";
const THEME_ATTRIBUTE: &str = "data-astryx-theme";

pub(super) fn use_root_theme_sync(mode: ThemeMode, name: String) {
    let is_nested = try_consume_context::<ThemeNestingContext>().is_some();
    let binding = use_hook(|| Rc::new(RefCell::new(None::<RootThemeSync>)));
    let cleanup = binding.clone();
    use_drop(move || {
        let previous = cleanup.borrow_mut().take();
        drop(previous);
    });
    use_effect(use_reactive(
        (&is_nested, &mode, &name),
        move |(is_nested, mode, name)| {
            let previous = binding.borrow_mut().take();
            drop(previous);
            if is_nested {
                return;
            }
            match RootThemeSync::attach(mode, &name) {
                Ok(next) => *binding.borrow_mut() = next,
                Err(_) => dev_error(
                    "Theme",
                    "Could not synchronize document root theme attributes",
                    &[],
                ),
            }
        },
    ));
}

struct RootThemeSync {
    root: HtmlElement,
}

impl RootThemeSync {
    fn attach(mode: ThemeMode, name: &str) -> Result<Option<Self>, JsValue> {
        let Some(root) = window()
            .and_then(|view| view.document())
            .and_then(|document| document.document_element())
        else {
            return Ok(None);
        };
        let root = root.dyn_into::<HtmlElement>()?;
        let binding = Self { root };
        match mode {
            ThemeMode::Light => binding.root.set_attribute(MODE_ATTRIBUTE, "light")?,
            ThemeMode::Dark => binding.root.set_attribute(MODE_ATTRIBUTE, "dark")?,
            ThemeMode::System => binding.root.remove_attribute(MODE_ATTRIBUTE)?,
        }
        binding.root.set_attribute(THEME_ATTRIBUTE, name)?;
        // motionKnobs.ts always resolves public themes to "system" at this pin.
        // Clear stale SSR/host marks; do not invent an "always" motion setting.
        set_root_reduced_motion_mark(&binding.root, false)?;
        binding
            .root
            .style()
            .remove_property(REDUCED_MOTION_PROPERTY)?;
        Ok(Some(binding))
    }
}

impl Drop for RootThemeSync {
    fn drop(&mut self) {
        // Upstream removes the synchronized attributes; it does not restore
        // their pre-mount values or arbitrate between independent root providers.
        let _ = self.root.remove_attribute(MODE_ATTRIBUTE);
        let _ = self.root.remove_attribute(THEME_ATTRIBUTE);
        let _ = set_root_reduced_motion_mark(&self.root, false);
        let _ = self.root.style().remove_property(REDUCED_MOTION_PROPERTY);
    }
}
