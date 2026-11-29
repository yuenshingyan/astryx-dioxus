//! Read-only persisted Lexical content and an invalid-state fallback.
use astryx_dioxus::{RichTextView, STYLES};
use dioxus::prelude::*;

const SAVED: &str = r##"{"root":{"children":[
  {"children":[{"detail":0,"format":0,"mode":"normal","style":"","text":"Saved notes","type":"text","version":1}],"direction":null,"format":"","indent":0,"type":"heading","version":1,"tag":"h2"},
  {"children":[{"detail":0,"format":1,"mode":"normal","style":"","text":"Read only. ","type":"text","version":1},
    {"children":[{"detail":0,"format":0,"mode":"normal","style":"","text":"See the project","type":"text","version":1}],"direction":null,"format":"","indent":0,"type":"link","version":1,"url":"https://github.com/meta/astryx","rel":null,"target":null,"title":null}],"direction":null,"format":"","indent":0,"type":"paragraph","version":1,"textFormat":0,"textStyle":""},
  {"type":"code","version":1,"language":"js","children":[{"type":"code-highlight","version":1,"highlightType":"keyword","text":"const"},{"type":"code-highlight","version":1,"text":" name = 'Astryx';"},{"type":"linebreak","version":1},{"type":"text","version":1,"text":"console.log(name);"}]},
  {"type":"code","version":1,"language":"plaintext","children":[{"type":"text","version":1,"text":"Copy preserves the original spacing."}]}
],"direction":null,"format":"","indent":0,"type":"root","version":1}}"##;

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut is_invalid = use_signal(|| false);
    let value = if is_invalid() { "{ incomplete" } else { SAVED };
    rsx! {
        document::Style { "{STYLES}" }
        main {
            button { onclick: move |_| is_invalid.toggle(),
                if is_invalid() { "Load saved notes" } else { "Load invalid state" }
            }
            RichTextView { value: value.to_owned(), error_fallback: rsx! { p { "Notes unavailable." } } }
        }
    }
}
