use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    HoverCard, RichTextMarkdownExtension, RichTextMarkdownSource, RichTextNode, RichTextNodeValue,
    RichTextView, RichTextViewError, TextDisplay, create_code_language,
    use_rich_text_view_namespace,
};

fn document(children: &str) -> String {
    format!(
        r#"{{"root":{{"children":[{children}],"direction":null,"format":"","indent":0,"type":"root","version":1}}}}"#
    )
}

fn view(value: String) -> String {
    let mut dom =
        VirtualDom::new_with_props(|value: String| rsx! { RichTextView { value } }, value);
    dom.rebuild_in_place();
    render(&dom)
}

#[test]
fn persisted_default_nodes_keep_document_semantics() {
    let html = view(document(
        r#"
        {"type":"heading","version":1,"tag":"h2","children":[{"type":"text","version":1,"text":"Heading","format":0,"mode":"normal","detail":0,"style":""}]},
        {"type":"paragraph","version":1,"children":[{"type":"text","version":1,"text":"Marked","format":7},{"type":"linebreak","version":1},{"type":"tab","version":1,"text":"\t"},{"type":"autolink","version":1,"url":"https://example.test","isUnlinked":true,"children":[{"type":"text","version":1,"text":"Unlinked"}]}]},
        {"type":"quote","version":1,"children":[{"type":"text","version":1,"text":"Quote"}]},
        {"type":"list","version":1,"tag":"ol","listType":"number","start":3,"children":[
          {"type":"listitem","version":1,"value":3,"children":[{"type":"text","version":1,"text":"Third"}]},
          {"type":"listitem","version":1,"value":4,"children":[{"type":"list","version":1,"tag":"ul","listType":"check","start":1,"children":[
            {"type":"listitem","version":1,"value":1,"checked":true,"children":[{"type":"text","version":1,"text":"Done"}]}]}]}]},
        {"type":"list","version":1,"tag":"ul","listType":"bullet","children":[{"type":"listitem","version":1,"$":{"astryxTask":true,"astryxTaskChecked":false},"children":[{"type":"text","text":"Pending"}]}]},
        {"type":"horizontalrule","version":1},
        {"type":"code","version":1,"language":"rust","children":[{"type":"code-highlight","version":1,"text":"let","highlightType":"keyword"},{"type":"linebreak","version":1},{"type":"text","version":1,"text":"  x"}]},
        {"type":"table","version":1,"children":[{"type":"tablerow","version":1,"children":[
          {"type":"tablecell","version":1,"headerState":1,"colSpan":2,"rowSpan":1,"children":[{"type":"paragraph","version":1,"children":[{"type":"text","version":1,"text":"Column"}]}]}]},
          {"type":"tablerow","version":1,"children":[{"type":"tablecell","version":1,"headerState":0,"colSpan":1,"rowSpan":1,"children":[{"type":"paragraph","version":1,"children":[]}]}]}]},
        {"type":"astryx-markdown-extension","version":1,"plugin":"custom","apiVersion":1,"name":"widget","display":"block","source":"<widget>","data":{"optional":null},"format":0}
        "#,
    ));
    for expected in [
        "contenteditable=\"false\"",
        "<h2>Heading</h2>",
        "<del><em><strong>Marked</strong></em></del>",
        "<span>Unlinked</span>",
        "<blockquote>Quote</blockquote>",
        "<ol start=3",
        "list-style-type:circle",
        "<li value=3>Third</li>",
        "type=\"checkbox\"",
        "disabled",
        "checked",
        "<hr",
        "<pre><code data-language=\"rust\">let<br/>  x</code></pre>",
        "<table aria-label=\"Table\">",
        "<th scope=\"col\" colspan=2",
        "min-inline-size:6ch;",
        "<p>Column</p></th>",
        "<td><p><br/></p></td>",
        "&#60;widget&#62;",
    ] {
        assert!(html.contains(expected), "missing {expected:?} from {html}");
    }
    assert_eq!(html.matches("data-richtext-task=").count(), 2, "{html}");
    assert!(!html.contains("role=\"textbox\""));
    assert!(!html.contains("<a "));
}

#[test]
fn stored_code_headers_follow_the_document_and_only_name_non_plain_languages() {
    let html = view(document(
        r#"
        {"type":"code","children":[{"type":"tab","text":"\t"},{"type":"code-highlight","text":"<&>"},{"type":"linebreak"}]},
        {"type":"code","language":"plaintext","children":[]},
        {"type":"code","language":"Plaintext","children":[{"type":"text","text":"Case-sensitive"}]},
        {"type":"paragraph","children":[{"type":"link","url":"/next","children":[{"type":"text","text":"Next"}]}]}
        "#,
    ));
    let (content, headers) = html.split_once("astryx-rich-text__code-headers").unwrap();
    assert!(
        content.contains("&#60;&#38;&#62;<br/><br/></code>"),
        "{content}"
    );
    assert!(content.contains("href=\"/next\""));
    assert!(!content.contains("<button"));
    assert_eq!(headers.matches("data-richtext-code-header=").count(), 3);
    assert_eq!(headers.matches("aria-label=\"Copy code\"").count(), 3);
    assert_eq!(headers.matches("astryx-rich-text__language").count(), 1);
    assert!(headers.contains(">Plaintext</span>"), "{headers}");
    assert!(!headers.contains("Case-sensitive"));
}

#[test]
fn serialized_text_and_link_metadata_cannot_become_markup_or_executable_destinations() {
    let html = view(document(
        r##"{"type":"paragraph","version":1,"children":[
          {"type":"text","version":1,"style":"background:url(https://example.test)","text":"<img> & \uD83D\uDE00"},
          {"type":"link","version":1,"url":"\tJaVa\nScRiPt:1","children":[{"type":"text","text":"Bad"}]},
          {"type":"link","version":1,"url":"data:image/png;base64,AA==","children":[{"type":"text","text":"Data"}]},
          {"type":"link","version":1,"url":"/docs?q=\"x\"&y=1#top","target":"_blank","rel":"external opener","title":"\" note","children":[{"type":"text","text":"Docs"}]}]}"##,
    ));
    assert!(html.contains("&#60;img&#62; &#38; 😀"), "{html}");
    assert!(!html.contains("background:url"));
    assert_eq!(html.matches("href=\"about:blank\"").count(), 2);
    assert!(
        html.contains("href=\"/docs?q=&#34;x&#34;&#38;y=1#top\""),
        "{html}"
    );
    assert!(html.contains("rel=\"external noopener noreferrer\""));
    assert!(html.contains("title=\"&#34; note\""));
}

#[test]
fn stored_languages_resolve_shared_alias_labels_without_changing_identifiers() {
    let value = document(
        r#"{"type":"code","language":"demo","children":[{"type":"text","text":"Sample"}]}"#,
    );
    let mut dom = VirtualDom::new_with_props(
        |value: String| {
            let tokenize = use_callback(|_: (String, String)| Vec::new());
            let language = |name: &str| {
                create_code_language(name.to_owned(), vec!["demo".to_owned()], tokenize)
            };
            rsx! { RichTextView { value, code_languages: vec![language("Earlier"), language("Label")] } }
        },
        value,
    );
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("<code data-language=\"demo\">Sample</code>"),
        "{html}"
    );
    assert!(html.contains(">Label</span>"), "{html}");
    assert!(!html.contains("Earlier"), "{html}");
}

fn render_badge(node: RichTextNodeValue<'_>, children: Element) -> Element {
    let label = node
        .get("label")
        .and_then(RichTextNodeValue::as_str)
        .ok_or(RichTextViewError::InvalidDocument)?;
    rsx! { mark { "{label}", {children} } }
}

fn render_mention(facts: RichTextMarkdownSource<'_>) -> Option<Element> {
    if facts.name != "mention" || facts.display != TextDisplay::Inline {
        return None;
    }
    let mention = facts.source.strip_prefix('@')?;
    Some(rsx! { mark { "{mention}" } })
}

#[component]
fn ViewPlugin() -> Element {
    let namespace = use_rich_text_view_namespace().unwrap_or_default();
    rsx! { aside { "Namespace: {namespace}" } }
}

#[test]
fn extensions_render_matching_schema_and_preserve_unclaimed_source() {
    let value = document(
        r#"{"type":"paragraph","children":[
            {"type":"badge","version":2,"label":"Approved","children":[{"type":"text","text":" draft","format":1}]},
            {"type":"astryx-markdown-extension","plugin":"mentions","name":"mention","apiVersion":1,"source":"@Ada","data":{"label":"Stale payload"},"format":5},
            {"type":"astryx-markdown-extension","plugin":"mentions","name":"mention","apiVersion":2,"source":"@Lin"},
            {"type":"astryx-markdown-extension","plugin":"mentions","name":"different-node","apiVersion":1,"source":"@Sam"},
            {"type":"astryx-markdown-extension","plugin":"other","name":"mention","apiVersion":1,"source":"@Lee"}
        ]}"#,
    );
    let app = |(value, has_extensions): (String, bool)| {
        let markdown_extensions = if has_extensions {
            vec![RichTextMarkdownExtension {
                plugin: "mentions".to_owned(),
                api_version: 1,
                render: render_mention,
            }]
        } else {
            Vec::new()
        };
        rsx! {
            RichTextView {
                value, markdown_extensions,
                nodes: vec![RichTextNode {
                    kind: "badge".to_owned(), version: 2, children_display: TextDisplay::Inline, render: render_badge,
                }],
                plugins: rsx! { ViewPlugin {} },
            }
        }
    };
    let mut dom = VirtualDom::new_with_props(app, (value.clone(), true));
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(
        html.contains("<mark>Approved<strong> draft</strong></mark>"),
        "{html}"
    );
    assert!(
        html.contains("<del><strong><mark>Ada</mark></strong></del>"),
        "{html}"
    );
    assert!(html.contains("<span>@Lin</span>"), "{html}");
    assert!(html.contains("<span>@Sam</span>"), "{html}");
    assert!(html.contains("<span>@Lee</span>"), "{html}");
    assert!(!html.contains("Stale payload"), "{html}");
    let mut without_extensions_dom = VirtualDom::new_with_props(app, (value, false));
    without_extensions_dom.rebuild_in_place();
    let without_extensions = render(&without_extensions_dom);
    assert!(without_extensions.contains("<span><del><strong>@Ada</strong></del></span>"));
    assert!(!without_extensions.contains("<mark>Ada</mark>"));
    assert!(
        html.contains("</p></div><aside>Namespace: astryx-view</aside>"),
        "{html}"
    );
}

#[test]
fn mismatched_custom_schema_selects_fallback() {
    for node in [
        r#"{"type":"badge","version":1,"label":"Should not render"}"#,
        r#"{"type":"badge","version":2,"label":false}"#,
    ] {
        let errors = Rc::new(RefCell::new(Vec::new()));
        let mut dom = VirtualDom::new_with_props(
            |(value, reported): (String, Rc<RefCell<Vec<RichTextViewError>>>)| {
                rsx! {
                    RichTextView {
                        value,
                        nodes: vec![RichTextNode {
                            kind: "badge".to_owned(), version: 2, children_display: TextDisplay::Inline, render: render_badge,
                        }],
                        error_fallback: rsx! { "Unsupported schema" },
                        on_parse_error: move |error| reported.borrow_mut().push(error),
                    }
                }
            },
            (document(node), Rc::clone(&errors)),
        );
        dom.rebuild_in_place();
        assert!(errors.borrow().is_empty());
        dom.render_immediate_to_vec();
        let html = render(&dom);
        assert!(html.contains("Unsupported schema"), "{html}");
        assert!(!html.contains("contenteditable"), "{html}");
        assert_eq!(&*errors.borrow(), &[RichTextViewError::InvalidDocument]);
    }
}

#[component]
fn PreviewPlugin() -> Element {
    let namespace = use_rich_text_view_namespace().unwrap_or_default();
    rsx! {
        HoverCard { content: rsx! { strong { "Preview for {namespace}" } },
            button { "Preview saved code" }
        }
    }
}

#[test]
fn plugins_mount_after_copy_controls_with_the_supplied_namespace() {
    let mut dom = VirtualDom::new(|| {
        let value = document(
            r#"{"type":"code","language":"plaintext","children":[{"type":"text","text":"Saved code"}]}"#,
        );
        rsx! {
            RichTextView {
                value, namespace: "reference".to_owned(),
                plugins: rsx! { ViewPlugin {} PreviewPlugin {} },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    let (content, plugins) = html
        .split_once("<aside>Namespace: reference</aside>")
        .expect("decorator mounted in the supplied namespace");
    assert!(
        content.contains("<pre><code>Saved code</code></pre>"),
        "{html}"
    );
    assert!(content.contains("aria-label=\"Copy code\""), "{html}");
    assert!(plugins.contains("astryx-hover-card"), "{html}");
    assert!(
        plugins.contains("<button>Preview saved code</button>"),
        "{html}"
    );
    assert!(
        plugins.contains("<strong>Preview for reference</strong>"),
        "{html}"
    );
}

#[component]
fn BrokenPlugin() -> Element {
    Err(RichTextViewError::InvalidDocument.into())
}

#[test]
fn a_plugin_render_error_replaces_the_document_and_reports_after_commit() {
    let errors = Rc::new(RefCell::new(Vec::new()));
    let reported = errors.clone();
    let state = Rc::new(Cell::new(None::<Signal<bool>>));
    let controller = state.clone();
    let app = move || {
        let reported = reported.clone();
        let is_corrected = use_signal(|| false);
        controller.set(Some(is_corrected));
        let value = if is_corrected() {
            document(r#"{"type":"paragraph","children":[{"type":"text","text":"Recovered"}]}"#)
        } else {
            document(r#"{"type":"paragraph","children":[{"type":"text","text":"Do not show"}]}"#)
        };
        let plugins = if is_corrected() {
            rsx! {}
        } else {
            rsx! { BrokenPlugin {} }
        };
        rsx! {
            RichTextView {
                value, plugins,
                error_fallback: rsx! { p { "Unavailable" } },
                on_parse_error: move |error| reported.borrow_mut().push(error),
            }
        }
    };
    let mut dom = VirtualDom::new_with_props(|app: _| call_app(&app), app);
    dom.rebuild_in_place();
    assert!(errors.borrow().is_empty());
    dom.render_immediate_to_vec();
    assert!(render(&dom).contains("Unavailable"));
    dom.render_immediate_to_vec();
    let html = render(&dom);
    assert!(!html.contains("Do not show"), "{html}");
    assert_eq!(&*errors.borrow(), &[RichTextViewError::InvalidDocument]);

    state.get().expect("mounted signal").set(true);
    dom.render_immediate_to_vec(); // Commit the corrected value, then clear the boundary.
    dom.render_immediate_to_vec(); // Render the document after the boundary is cleared.
    let html = render(&dom);
    assert!(html.contains("<p>Recovered</p>"), "{html}");
    assert!(!html.contains("Unavailable"), "{html}");
    assert_eq!(&*errors.borrow(), &[RichTextViewError::InvalidDocument]);
}

fn call_app(app: &impl Fn() -> Element) -> Element {
    app()
}

#[test]
fn fallback_is_atomic_reports_once_after_commit_and_recovers() {
    let errors = Rc::new(RefCell::new(Vec::new()));
    let reported = errors.clone();
    let state = Rc::new(Cell::new(None::<Signal<String>>));
    let controller = state.clone();
    let app = move || {
        let value = use_signal(|| "{ malformed".to_owned());
        controller.set(Some(value));
        let reported = reported.clone();
        rsx! {
            RichTextView { value: value(), id: "saved", class: "consumer-view",
                error_fallback: rsx! { p { "Unavailable" } },
                on_parse_error: move |error| reported.borrow_mut().push(error),
            }
        }
    };
    let mut dom = VirtualDom::new_with_props(|app: _| call_app(&app), app);
    dom.rebuild_in_place();
    assert!(errors.borrow().is_empty());
    dom.render_immediate_to_vec();
    let html = render(&dom);
    assert!(html.contains("id=\"saved\""));
    assert!(html.contains("consumer-view"));
    assert!(html.contains("Unavailable"));
    assert!(!html.contains("contenteditable"));
    assert_eq!(&*errors.borrow(), &[RichTextViewError::InvalidJson]);

    let mut value = state.get().expect("mounted signal");
    value.set(document(r#"{"type":"code","language":"rs","children":[{"type":"text","text":"Do not show"}]},{"type":"foreign","version":1}"#));
    dom.render_immediate_to_vec();
    dom.render_immediate_to_vec();
    let html = render(&dom);
    assert!(html.contains("Unavailable"));
    assert!(!html.contains("Do not show"));
    assert!(!html.contains("Copy code"));
    assert_eq!(
        &*errors.borrow(),
        &[
            RichTextViewError::InvalidJson,
            RichTextViewError::UnregisteredNode
        ]
    );

    value.set(document(
        r#"{"type":"paragraph","children":[{"type":"text","text":"Recovered"}]}"#,
    ));
    dom.render_immediate_to_vec();
    let html = render(&dom);
    assert!(html.contains("<p>Recovered</p>"));
    assert!(!html.contains("Unavailable"));
    assert_eq!(errors.borrow().len(), 2);
}

#[test]
fn failures_without_fallback_leave_an_empty_view_and_keep_the_host() {
    for (value, plugins_fail) in [
        ("# Markdown".to_owned(), false),
        ("null".to_owned(), false),
        ("{}".to_owned(), false),
        (
            r#"{"root":{"type":"root","children":null}}"#.to_owned(),
            false,
        ),
        (document(r#"{"type":"foreign","version":1}"#), false),
        (
            document(
                r#"{"type":"paragraph","children":[{"type":"text","text":"Hidden by render failure"}]}"#,
            ),
            true,
        ),
    ] {
        let mut dom = VirtualDom::new_with_props(
            |(value, plugins_fail): (String, bool)| {
                let plugins = if plugins_fail {
                    rsx! { BrokenPlugin {} }
                } else {
                    rsx! {}
                };
                rsx! {
                    RichTextView { id: "default-fallback", value, plugins }
                    p { "Host still mounted" }
                }
            },
            (value, plugins_fail),
        );
        dom.rebuild_in_place();
        dom.render_immediate_to_vec();
        let html = render(&dom);
        let (view, host) = html
            .split_once("</div>")
            .expect("view root remains mounted");
        assert!(view.contains("id=\"default-fallback\""), "{html}");
        assert_eq!(
            view.strip_prefix("<div ")
                .unwrap()
                .split_once('>')
                .unwrap()
                .1,
            "",
            "{html}"
        );
        assert_eq!(host, "<p>Host still mounted</p>");
    }
}
