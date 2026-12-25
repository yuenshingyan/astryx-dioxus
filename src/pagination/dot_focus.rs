#[cfg(target_arch = "wasm32")]
use self::browser::focus_dot as focus_browser_dot;

#[derive(Clone, Copy)]
pub(super) enum DotNavigation {
    First,
    Last,
    Previous,
    Next,
    Left,
    Right,
}

#[cfg(any(target_arch = "wasm32", test))]
impl DotNavigation {
    fn target(self, page: u32, total: u32, is_rtl: bool) -> Option<u32> {
        if total == 0 || page == 0 || page > total {
            return None;
        }
        Some(match self {
            Self::First => 1,
            Self::Last => total,
            Self::Previous | Self::Next | Self::Left | Self::Right => {
                let is_backward = matches!(self, Self::Previous)
                    || matches!((self, is_rtl), (Self::Left, false) | (Self::Right, true));
                if is_backward {
                    if page == 1 { total } else { page - 1 }
                } else if page == total {
                    1
                } else {
                    page + 1
                }
            }
        })
    }
}

pub(super) fn focus_dot(id: &str, page: u32, total: u32, navigation: DotNavigation) -> Option<u32> {
    #[cfg(target_arch = "wasm32")]
    {
        focus_browser_dot(id, page, total, navigation)
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        let _ = (id, page, total, navigation);
        None
    }
}

#[cfg(target_arch = "wasm32")]
mod browser {
    use wasm_bindgen::{JsCast, JsValue, prelude::wasm_bindgen};
    use web_sys::{Element, window};

    use super::DotNavigation;

    #[wasm_bindgen]
    extern "C" {
        #[wasm_bindgen(extends = Element, js_name = Element)]
        type FocusableElement;

        #[wasm_bindgen(method, structural, catch, js_name = focus)]
        fn focus_element(this: &FocusableElement) -> Result<(), JsValue>;
    }

    pub(super) fn focus_dot(
        id: &str,
        page: u32,
        total: u32,
        navigation: DotNavigation,
    ) -> Option<u32> {
        let document = window()?.document()?;
        let group = document.get_element_by_id(id)?;
        let source = document.get_element_by_id(&format!("{id}-{page}"))?;
        if source.get_attribute("aria-disabled").as_deref() == Some("true") {
            return None;
        }
        let view = group.owner_document()?.default_view()?;
        let style = view.get_computed_style(&group).ok()??;
        let is_rtl = style.get_property_value("direction").ok()?.trim() == "rtl";
        let target = navigation.target(page, total, is_rtl)?;
        let next = document.get_element_by_id(&format!("{id}-{target}"))?;
        next.unchecked_ref::<FocusableElement>()
            .focus_element()
            .ok()?;
        Some(target)
    }
}

#[cfg(test)]
mod tests {
    use super::DotNavigation;

    #[test]
    fn directional_keys_preserve_rtl_and_boundary_wrap() {
        for (navigation, is_rtl, page, expected) in [
            (DotNavigation::First, false, 3, 1),
            (DotNavigation::Last, true, 1, 3),
            (DotNavigation::Previous, false, 1, 3),
            (DotNavigation::Previous, true, 1, 3),
            (DotNavigation::Next, false, 3, 1),
            (DotNavigation::Next, true, 3, 1),
            (DotNavigation::Left, false, 1, 3),
            (DotNavigation::Left, true, 3, 1),
            (DotNavigation::Right, false, 3, 1),
            (DotNavigation::Right, true, 1, 3),
        ] {
            assert_eq!(navigation.target(page, 3, is_rtl), Some(expected));
        }
        assert_eq!(
            DotNavigation::Next.target(u32::MAX, u32::MAX, false),
            Some(1)
        );
        assert_eq!(DotNavigation::Previous.target(1, 1, true), Some(1));
        assert_eq!(DotNavigation::First.target(0, 3, false), None);
        assert_eq!(DotNavigation::Last.target(1, 0, false), None);
    }
}
