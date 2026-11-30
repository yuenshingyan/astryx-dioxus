use std::future::Future;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{UseClipboardOptions, use_clipboard};

#[test]
fn defaults_to_silent_confirmation_for_two_seconds() {
    let options = UseClipboardOptions::default();
    assert_eq!(options.announce, None);
    assert_eq!(options.reset_after_ms, 2000);
}

#[test]
fn unsupported_clipboard_returns_false_without_feedback() {
    fn app() -> Element {
        let clipboard = use_clipboard(
            "copy-value",
            UseClipboardOptions {
                announce: Some("Copié".into()),
                reset_after_ms: 400,
            },
        );
        assert!(!clipboard.is_copied());
        let mut write = std::pin::pin!(clipboard.copy("value"));
        let mut cx = Context::from_waker(Waker::noop());
        assert_eq!(write.as_mut().poll(&mut cx), Poll::Ready(false));
        assert!(!clipboard.is_copied());
        rsx! { button { id: "copy-value", "Copy" } }
    }

    let mut dom = VirtualDom::new(app);
    dom.provide_root_context(Rc::new(document::NoOpDocument) as Rc<dyn document::Document>);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("Copy</button>"), "{html}");
    assert!(
        !html.contains("Copié") && !html.contains("aria-live"),
        "{html}"
    );
}
