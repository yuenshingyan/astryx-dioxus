use dioxus::prelude::*;

use astryx_dioxus::{BadgeVariant, ChatComposerToken, ChatComposerTokenElement};

#[component]
pub(super) fn ChatComposerTokenElementExamples() -> Element {
    rsx! {
        section { id: "chat-composer-token-element-examples",
            h2 { "ChatComposerTokenElement" }
            div { id: "chat-composer-standalone-tokens",
                "Ask "
                ChatComposerTokenElement { token: ChatComposerToken::badge("@ada", "Ada", Some(BadgeVariant::BLUE), None) }
                " about "
                ChatComposerTokenElement { token: ChatComposerToken::Custom { value: "#design".into(), render: Callback::new(|()| rsx! { strong { "Design" } }) } }
            }
        }
    }
}
