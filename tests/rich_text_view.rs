use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{RichTextView, RichTextViewError};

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
        "aria-label=\"Table\"",
        "<th scope=\"col\" colspan=2><p>Column</p></th>",
        "<td><p><br/></p></td>",
        "&#60;widget&#62;",
    ] {
        assert!(html.contains(expected), "missing {expected:?} from {html}");
    }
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
fn invalid_input_without_fallback_shows_no_document() {
    for value in [
        "# Markdown",
        "null",
        "{}",
        r#"{"root":{"type":"root","children":null}}"#,
    ] {
        let html = view(value.to_owned());
        assert!(!html.contains("contenteditable"), "{html}");
    }
}
