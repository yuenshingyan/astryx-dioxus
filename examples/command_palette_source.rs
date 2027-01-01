//! Controlled source/picker and cancellation diagnostics. No live network calls.
use dioxus::prelude::*;

use astryx_dioxus::{
    CommandPaletteWithOptions, STYLES, TypeaheadOption, TypeaheadSearchContext,
    TypeaheadSearchResult, TypeaheadSearchSource,
};

#[cfg(target_arch = "wasm32")]
#[path = "showcase/demo_async.rs"]
mod demo_async;

fn main() {
    dioxus::launch(App);
}

fn entry(id: &str, label: &str, group: Option<&str>, is_disabled: bool) -> TypeaheadOption {
    TypeaheadOption {
        id: id.into(),
        label: label.into(),
        group: group.map(str::to_owned),
        description: None,
        element: None,
        is_disabled,
    }
}
fn entries() -> Vec<TypeaheadOption> {
    vec![
        entry("u", "Ungrouped", None, false),
        entry("a", "Alpha", Some("First"), false),
        entry("b", "Beta", Some("Second"), false),
        entry("a2", "Another", Some("First"), false),
        entry("d", "Disabled", Some("Second"), true),
        entry("blank", "Blank group", Some(""), false),
    ]
}
fn pending_answer(query: String) -> TypeaheadSearchResult {
    #[cfg(target_arch = "wasm32")]
    let response = pending_probe::receive(&query);
    #[cfg(not(target_arch = "wasm32"))]
    let response = {
        drop(query);
        std::future::ready(Vec::<(String, String)>::new())
    };
    TypeaheadSearchResult::Pending(Box::pin(async move {
        response
            .await
            .into_iter()
            .map(|(id, label)| entry(&id, &label, Some("Fetched"), false))
            .collect()
    }))
}

#[cfg(target_arch = "wasm32")]
mod pending_probe {
    use std::cell::Cell;
    use std::future::Future;
    use std::rc::Rc;

    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::{JsCast, JsValue};
    use web_sys::Window;
    use web_sys::js_sys::{Array, Map, Object, Reflect};

    use super::demo_async::{Settlement, wait_for};

    type Rows = Vec<(String, String)>;

    pub(super) fn receive(query: &str) -> impl Future<Output = Rows> + use<> {
        let (settle, result) = wait_for(None);
        let registration = Request::register(query, settle);
        async move {
            let Some(_registration) = registration else {
                return Vec::new();
            };
            result.await.unwrap_or_default()
        }
    }

    struct Request {
        window: Window,
        requests: Map,
        key: JsValue,
        is_finished: Rc<Cell<bool>>,
        _finish: Closure<dyn Fn(JsValue)>,
    }

    impl Request {
        fn register(query: &str, settle: Settlement<Rows>) -> Option<Self> {
            let window = web_sys::window()?;
            let requests_key = JsValue::from_str("paletteRequests");
            let requests = match Reflect::get(window.as_ref(), &requests_key).ok()? {
                value if value.is_null() || value.is_undefined() => {
                    let requests = Map::new();
                    set(window.as_ref(), &requests_key, requests.as_ref())?;
                    requests
                }
                value => value.dyn_into::<Map>().ok()?,
            };
            let sequence = JsValue::from_str("paletteRequestSequence");
            let key = JsValue::from_f64(counter(&window, &sequence) + 1.0);
            set(window.as_ref(), &sequence, &key)?;
            let cancelled = JsValue::from_str("paletteCancelled");
            let count = Reflect::get(window.as_ref(), &cancelled).ok()?;
            if count.is_null() || count.is_undefined() {
                set(window.as_ref(), &cancelled, &JsValue::from_f64(0.0))?;
            }

            let is_finished = Rc::new(Cell::new(false));
            let finished = is_finished.clone();
            let finish = Closure::wrap_aborting(Box::new(move |rows: JsValue| {
                if !finished.replace(true) {
                    settle(parse_rows(rows).unwrap_or_default());
                }
            }) as Box<dyn Fn(JsValue)>);
            let request = Object::new();
            set(
                request.as_ref(),
                &JsValue::from_str("query"),
                &JsValue::from_str(query),
            )?;
            set(
                request.as_ref(),
                &JsValue::from_str("finish"),
                finish.as_ref(),
            )?;
            requests.set(&key, request.as_ref());
            Some(Self {
                window,
                requests,
                key,
                is_finished,
                _finish: finish,
            })
        }
    }

    impl Drop for Request {
        fn drop(&mut self) {
            self.requests.delete(&self.key);
            if !self.is_finished.get() {
                let property = JsValue::from_str("paletteCancelled");
                let count = counter(&self.window, &property);
                let _ = set(
                    self.window.as_ref(),
                    &property,
                    &JsValue::from_f64(count + 1.0),
                );
            }
        }
    }

    fn parse_rows(rows: JsValue) -> Option<Rows> {
        let rows = rows.dyn_into::<Array>().ok()?;
        rows.iter()
            .map(|row| {
                let row = row.dyn_into::<Array>().ok()?;
                if row.length() != 2 {
                    return None;
                }
                Some((row.get(0).as_string()?, row.get(1).as_string()?))
            })
            .collect()
    }

    fn counter(window: &Window, key: &JsValue) -> f64 {
        Reflect::get(window.as_ref(), key)
            .ok()
            .and_then(|value| value.as_f64())
            .unwrap_or_default()
    }

    fn set(target: &JsValue, key: &JsValue, value: &JsValue) -> Option<()> {
        Reflect::set(target, key, value).ok()?.then_some(())
    }
}

#[derive(Clone, Copy, PartialEq)]
enum SourceChoice {
    Local,
    Pending,
    DelayedBootstrap,
    Replacement,
}
#[derive(Clone, Copy, PartialEq)]
enum CommitPolicy {
    Accept,
    Refuse,
    Defer,
}

#[component]
fn App() -> Element {
    let mut should_mount = use_signal(|| true);
    rsx! {
        document::Style { "{STYLES}" }
        button { id:"owner-toggle",onclick:move |_|should_mount.toggle(),"Toggle palette owner" }
        if should_mount() { Harness {} }
    }
}

#[component]
fn Harness() -> Element {
    let mut is_open = use_signal(|| true);
    let mut source_choice = use_signal(|| SourceChoice::Local);
    let mut policy = use_signal(|| CommitPolicy::Accept);
    let mut is_picker = use_signal(|| true);
    let mut selected = use_signal(|| "b".to_owned());
    let mut deferred = use_signal(|| None::<String>);
    let mut callback_version = use_signal(|| 0_u32);
    let mut activated = use_signal(String::new);
    let mut close_requests = use_signal(|| 0_u32);
    let mut publishers = use_signal(Vec::<TypeaheadSearchContext>::new);
    let search = use_callback(move |(query, context): (String, TypeaheadSearchContext)| {
        publishers.write().push(context);
        pending_answer(query)
    });
    let bootstrap = use_callback(move |()| TypeaheadSearchResult::Ready(entries()));
    let delayed_bootstrap = use_callback(move |()| pending_answer("bootstrap".into()));
    let replacement = use_callback(move |_: (String, TypeaheadSearchContext)| {
        TypeaheadSearchResult::Ready(vec![entry("new", "Replacement", Some("New"), false)])
    });
    let source = match source_choice() {
        SourceChoice::Local => TypeaheadSearchSource::Local(entries()),
        SourceChoice::Pending => TypeaheadSearchSource::Custom {
            search,
            bootstrap: Some(bootstrap),
        },
        SourceChoice::DelayedBootstrap => TypeaheadSearchSource::Custom {
            search,
            bootstrap: Some(delayed_bootstrap),
        },
        SourceChoice::Replacement => TypeaheadSearchSource::Custom {
            search: replacement,
            bootstrap: Some(bootstrap),
        },
    };
    let version = callback_version();
    let picker_value = if is_picker() { Some(selected()) } else { None };
    rsx! {
        button { id:"close",onclick:move |_|is_open.set(false),"Close" }
        button { id:"open",onclick:move |_|is_open.set(true),"Open" }
        button { id:"local",onclick:move |_|source_choice.set(SourceChoice::Local),"Local source" }
        button { id:"pending",onclick:move |_|source_choice.set(SourceChoice::Pending),"Pending source" }
        button { id:"delayed",onclick:move |_|source_choice.set(SourceChoice::DelayedBootstrap),"Delayed bootstrap" }
        button { id:"replace",onclick:move |_|source_choice.set(SourceChoice::Replacement),"Replace source" }
        button { id:"picker",onclick:move |_|is_picker.toggle(),"Toggle picker" }
        button { id:"refuse",onclick:move |_|policy.set(CommitPolicy::Refuse),"Refuse value" }
        button { id:"defer",onclick:move |_|policy.set(CommitPolicy::Defer),"Defer value" }
        button { id:"accept",onclick:move |_|policy.set(CommitPolicy::Accept),"Accept value" }
        button { id:"commit",onclick:move |_|{if let Some(value)=deferred.take(){selected.set(value);}},"Commit deferred" }
        button { id:"callback",onclick:move |_|callback_version+=1,"Replace callback capture" }
        button { id:"late-publish",onclick:move |_|{
            if let Some(context)=publishers.read().first() {context.update(vec![entry("late","Obsolete",None,false)]);}
        },"Publish from retained contexts" }
        button { id:"publish-all",onclick:move |_|{
            for context in publishers.read().iter() { context.update(vec![entry("late","Obsolete",None,false)]); }
        },"Publish all retained contexts" }
        button { id:"partial",onclick:move |_|{
            if let Some(context)=publishers.read().last() {context.update(vec![entry("partial","Partial answer",None,false)]);}
        },"Publish current partial answer" }
        output { id:"selected","{selected}" }
        output { id:"activated","{activated}" }
        output { id:"close-requests","{close_requests}" }
        output { id:"callback-version","{version}" }
        CommandPaletteWithOptions {
            is_open:is_open(),is_inline:true,label:"Source commands",search_source:source,
            value:picker_value,max_height:360,
            on_open_change:move |open:bool|{if !open {close_requests+=1;}},
            on_value_change:move |value:String|{
                activated.set(format!("{value}:{version}"));
                match policy() {CommitPolicy::Accept=>selected.set(value),CommitPolicy::Refuse=>{},CommitPolicy::Defer=>deferred.set(Some(value))}
            },
            empty_search_text:rsx!{strong {"Nothing matches"}},
            empty_bootstrap_text:rsx!{em {"Start searching"}},
            format_result_count:move |count|format!("Found {count} commands"),
        }
    }
}
