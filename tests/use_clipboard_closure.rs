use std::cell::{Cell, RefCell};
use std::future::{Future, pending, ready};
use std::rc::Rc;
use std::task::{Context, Poll, Waker};

use dioxus::prelude::*;
use dioxus_ssr::render;

use self::clipboard::{
    ClipboardBoundary, ClipboardReset, ClipboardWrite, UseClipboard, UseClipboardOptions,
    use_clipboard, use_clipboard_with_boundary,
};

// Compile the actual hook owner so its approved private boundary stays private
// in the library. Announcements still use the real library hook, not a mock.
#[path = "../src/hooks/use_clipboard/mod.rs"]
mod clipboard;
mod use_announce {
    pub use astryx_dioxus::use_announce;
}

#[derive(Clone, Default)]
struct RecordingClipboard {
    writes: Rc<RefCell<Vec<String>>>,
    resets: Rc<RefCell<Vec<u32>>>,
    is_written: Rc<Cell<bool>>,
}

impl ClipboardBoundary for RecordingClipboard {
    fn start_write(&self, text: &str) -> ClipboardWrite {
        self.writes.borrow_mut().push(text.to_owned());
        Box::pin(ready(self.is_written.get()))
    }

    fn start_reset_timer(&self, delay_ms: u32) -> Option<ClipboardReset> {
        self.resets.borrow_mut().push(delay_ms);
        Some(Box::pin(pending()))
    }
}

#[derive(Clone)]
struct Fixture {
    handle: Rc<RefCell<Option<UseClipboard>>>,
    options: UseClipboardOptions,
    boundary: RecordingClipboard,
}

fn copy_control() -> Element {
    let fixture = consume_context::<Fixture>();
    let clipboard = use_clipboard_with_boundary("closure-copy", fixture.options, fixture.boundary);
    *fixture.handle.borrow_mut() = Some(clipboard);
    let label = if clipboard.is_copied() {
        "Copied"
    } else {
        "Copy"
    };
    rsx! { button { id: "closure-copy", "{label}" } }
}

fn mount(boundary: RecordingClipboard, options: UseClipboardOptions) -> (VirtualDom, UseClipboard) {
    let handle = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new(copy_control);
    dom.provide_root_context(Fixture {
        handle: handle.clone(),
        options,
        boundary,
    });
    dom.rebuild_in_place();
    let clipboard = handle.borrow().expect("mounted clipboard handle");
    (dom, clipboard)
}

fn settle(write: impl Future<Output = bool>) -> bool {
    let mut write = std::pin::pin!(write);
    let mut cx = Context::from_waker(Waker::noop());
    match write.as_mut().poll(&mut cx) {
        Poll::Ready(is_written) => is_written,
        Poll::Pending => panic!("recording clipboard writes settle immediately"),
    }
}

#[test]
fn failed_copies_start_immediately_and_never_schedule_confirmation() {
    for announce in [None, Some("Copié 📋".to_owned())] {
        let boundary = RecordingClipboard::default();
        let (dom, clipboard) = mount(
            boundary.clone(),
            UseClipboardOptions {
                announce,
                reset_after_ms: 375,
            },
        );
        for attempt in 1..=2 {
            let write = dom.in_scope(ScopeId::ROOT, || clipboard.copy("  valeur 📋\n"));
            // The native write starts before the returned future is polled.
            assert_eq!(boundary.writes.borrow().len(), attempt);
            assert!(
                boundary
                    .writes
                    .borrow()
                    .iter()
                    .all(|text| text == "  valeur 📋\n"),
                "the boundary receives the exact caller text"
            );
            assert!(!settle(write));
            assert!(!clipboard.is_copied());
        }
        assert!(boundary.resets.borrow().is_empty());
        let html = render(&dom);
        assert!(html.contains("Copy</button>"), "{html}");
        assert!(
            !html.contains("Copied") && !html.contains("Copié"),
            "{html}"
        );
        assert!(!html.contains("style=") && !html.contains("375"), "{html}");
    }
}

#[test]
fn copy_after_owner_unmount_returns_false_without_starting_browser_work() {
    let boundary = RecordingClipboard::default();
    let (dom, clipboard) = mount(boundary.clone(), UseClipboardOptions::default());
    drop(dom);
    let before = boundary.writes.borrow().len();
    assert!(!settle(clipboard.copy("not copied")));
    assert_eq!(boundary.writes.borrow().len(), before);
    assert!(boundary.resets.borrow().is_empty());
}

#[test]
fn successful_copies_restart_confirmation_but_failures_leave_it_alone() {
    let boundary = RecordingClipboard::default();
    boundary.is_written.set(true);
    let (dom, clipboard) = mount(
        boundary.clone(),
        UseClipboardOptions {
            announce: None,
            reset_after_ms: 375,
        },
    );
    assert!(settle(
        dom.in_scope(ScopeId::ROOT, || clipboard.copy("first"))
    ));
    assert!(clipboard.is_copied());
    assert_eq!(*boundary.resets.borrow(), vec![375]);

    boundary.is_written.set(false);
    assert!(!settle(
        dom.in_scope(ScopeId::ROOT, || clipboard.copy("failed"))
    ));
    assert!(clipboard.is_copied());
    assert_eq!(*boundary.resets.borrow(), vec![375]);

    boundary.is_written.set(true);
    assert!(settle(
        dom.in_scope(ScopeId::ROOT, || clipboard.copy("latest"))
    ));
    assert!(clipboard.is_copied());
    assert_eq!(*boundary.resets.borrow(), vec![375, 375]);
    assert_eq!(*boundary.writes.borrow(), vec!["first", "failed", "latest"]);
}

#[test]
fn an_outstanding_success_after_owner_unmount_does_not_schedule_feedback() {
    let boundary = RecordingClipboard::default();
    boundary.is_written.set(true);
    let (dom, clipboard) = mount(boundary.clone(), UseClipboardOptions::default());
    let write = dom.in_scope(ScopeId::ROOT, || clipboard.copy("started while mounted"));
    assert_eq!(*boundary.writes.borrow(), vec!["started while mounted"]);
    drop(dom);
    assert!(settle(write));
    assert!(boundary.resets.borrow().is_empty());
    assert!(!settle(clipboard.copy("called after disposal")));
    assert_eq!(*boundary.writes.borrow(), vec!["started while mounted"]);
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn default_server_boundary_stays_unavailable_without_feedback() {
    fn app() -> Element {
        let clipboard = use_clipboard("server-copy", UseClipboardOptions::default());
        assert!(!settle(clipboard.copy("not copied")));
        assert!(!clipboard.is_copied());
        rsx! { button { id: "server-copy", "Copy" } }
    }

    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    assert_eq!(render(&dom), "<button id=\"server-copy\">Copy</button>");
}
