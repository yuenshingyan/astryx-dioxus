#![cfg(not(target_arch = "wasm32"))]

use std::cell::Cell;
use std::future::Future;
use std::pin::pin;
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{UseClipboard, UseClipboardOptions, use_clipboard};

#[derive(Clone)]
struct Fixture {
    handle: Rc<Cell<Option<UseClipboard>>>,
    options: UseClipboardOptions,
}

#[component]
fn CopyControl() -> Element {
    let fixture = consume_context::<Fixture>();
    let clipboard = use_clipboard("rust-only-copy", fixture.options);
    fixture.handle.set(Some(clipboard));
    let label = if clipboard.is_copied() {
        "Copied"
    } else {
        "Copy"
    };
    rsx! { button { id: "rust-only-copy", "{label}" } }
}

fn mount(options: UseClipboardOptions) -> (VirtualDom, UseClipboard) {
    let handle = Rc::new(Cell::new(None));
    let mut dom = VirtualDom::new(CopyControl);
    dom.provide_root_context(Fixture {
        handle: Rc::clone(&handle),
        options,
    });
    dom.rebuild_in_place();
    (dom, handle.get().expect("mounted clipboard handle"))
}

fn assert_unavailable(write: impl Future<Output = bool>) {
    let mut write = pin!(write);
    let mut context = Context::from_waker(Waker::noop());
    assert_eq!(write.as_mut().poll(&mut context), Poll::Ready(false));
}

#[test]
fn unsupported_writes_resolve_without_copied_feedback_or_announcements() {
    for announce in [None, Some("Copié 📋".to_owned())] {
        let (dom, clipboard) = mount(UseClipboardOptions {
            announce,
            reset_after_ms: u32::MAX,
        });
        let first = dom.in_scope(ScopeId::ROOT, || {
            let text = String::from("  valeur 📋\n");
            clipboard.copy(&text)
        });
        let second = dom.in_scope(ScopeId::ROOT, || clipboard.copy("next"));
        assert_unavailable(second);
        assert_unavailable(first);
        assert!(!clipboard.is_copied());
        let html = render(&dom);
        assert!(html.contains("Copy</button>"), "{html}");
        assert!(
            !html.contains("Copied") && !html.contains("Copié"),
            "{html}"
        );
    }
}

#[test]
fn copied_handle_and_outstanding_future_fail_after_owner_is_disposed() {
    let (dom, clipboard) = mount(UseClipboardOptions::default());
    let outstanding = dom.in_scope(ScopeId::ROOT, || clipboard.copy("started while mounted"));
    drop(dom);
    assert_unavailable(outstanding);
    assert_unavailable(clipboard.copy("called after disposal"));
}
