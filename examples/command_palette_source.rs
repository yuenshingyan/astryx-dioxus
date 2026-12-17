//! Controlled source/picker and cancellation diagnostics. No live network calls.
use dioxus::prelude::*;

use astryx_dioxus::{
    CommandPaletteWithOptions, STYLES, TypeaheadOption, TypeaheadSearchContext,
    TypeaheadSearchResult, TypeaheadSearchSource,
};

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
struct Request(document::Eval);
impl Request {
    async fn receive(mut self) -> Vec<TypeaheadOption> {
        let rows = self
            .0
            .recv::<Vec<(String, String)>>()
            .await
            .unwrap_or_default();
        rows.into_iter()
            .map(|(id, label)| entry(&id, &label, Some("Fetched"), false))
            .collect()
    }
}
impl Drop for Request {
    fn drop(&mut self) {
        let _ = self.0.send("dispose");
    }
}

fn pending_answer(query: String) -> TypeaheadSearchResult {
    let controller = document::eval(include_str!("showcase/command_palette_pending.js"));
    let _ = controller.send(query);
    TypeaheadSearchResult::Pending(Box::pin(Request(controller).receive()))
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
        // The owned receiver keeps the Drop guard, not only its Copy Eval field.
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
