//! Meta Astryx `utils/coarsePointer.ts`, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`.

use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::js_sys::{Function, Reflect};
use web_sys::{Event, MediaQueryList, Window};

use super::touch_queries::TOUCH_QUERY;

/// Read the current primary pointer query in the supplied document view.
/// Missing views or unavailable media queries do not match.
pub(crate) fn is_coarse_pointer(view: Option<&Window>) -> bool {
    matches_media_query(view, TOUCH_QUERY)
}

pub(crate) fn matches_media_query(view: Option<&Window>, query: &str) -> bool {
    view.and_then(|view| view.match_media(query).ok().flatten())
        .is_some_and(|query| query.matches())
}

/// A media-query listener whose registration ends with its owner.
pub(crate) struct PointerSubscription {
    query: MediaQueryList,
    callback: Closure<dyn Fn(Event)>,
    is_legacy: bool,
}

impl Drop for PointerSubscription {
    fn drop(&mut self) {
        if self.is_legacy {
            let _ = legacy_listener(&self.query, "removeListener", self.callback.as_js_value());
        } else {
            let _ = self.query.remove_event_listener_with_callback(
                "change",
                self.callback.as_js_value().unchecked_ref(),
            );
        }
    }
}

fn legacy_listener(
    query: &MediaQueryList,
    method: &str,
    callback: &JsValue,
) -> Result<(), JsValue> {
    Reflect::get(query, &method.into())?
        .dyn_into::<Function>()?
        .call1(query, callback)?;
    Ok(())
}

pub(crate) fn watch_coarse_pointer(
    view: &Window,
    listener: impl Fn(bool) + 'static,
) -> Result<Option<PointerSubscription>, JsValue> {
    watch_media_query(view, TOUCH_QUERY, listener)
}

pub(crate) fn watch_media_query(
    view: &Window,
    query: &str,
    listener: impl Fn(bool) + 'static,
) -> Result<Option<PointerSubscription>, JsValue> {
    let Some(query) = view.match_media(query)? else {
        return Ok(None);
    };
    let read = query.clone();
    let callback: Closure<dyn Fn(Event)> =
        Closure::own_assert_unwind_safe(move |_| listener(read.matches()));
    let is_legacy = !Reflect::get(&query, &"addEventListener".into())?.is_function();
    if is_legacy {
        legacy_listener(&query, "addListener", callback.as_js_value())?;
    } else {
        query.add_event_listener_with_callback("change", callback.as_js_value().unchecked_ref())?;
    }
    Ok(Some(PointerSubscription {
        query,
        callback,
        is_legacy,
    }))
}
