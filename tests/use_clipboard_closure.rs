use std::cell::RefCell;
use std::future::Future;
use std::rc::Rc;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};

use dioxus::document::{Document, DocumentContext, Eval, NoOpDocument};
use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{UseClipboard, UseClipboardOptions, use_clipboard};

struct RecordingDocument {
    scripts: Arc<Mutex<Vec<String>>>,
}

impl Document for RecordingDocument {
    fn eval(&self, js: String) -> Eval {
        self.scripts.lock().expect("script log").push(js.clone());
        NoOpDocument.eval(js)
    }
}

#[derive(Clone)]
struct Fixture {
    handle: Rc<RefCell<Option<UseClipboard>>>,
    options: UseClipboardOptions,
}

fn copy_control() -> Element {
    let fixture = consume_context::<Fixture>();
    let clipboard = use_clipboard("closure-copy", fixture.options);
    *fixture.handle.borrow_mut() = Some(clipboard);
    let label = if clipboard.is_copied() {
        "Copied"
    } else {
        "Copy"
    };
    rsx! { button { id: "closure-copy", "{label}" } }
}

#[test]
fn failed_copies_start_immediately_and_never_schedule_confirmation() {
    for announce in [None, Some("Copié 📋".to_owned())] {
        let scripts = Arc::new(Mutex::new(Vec::new()));
        let handle = Rc::new(RefCell::new(None));
        let mut dom = VirtualDom::new(copy_control);
        let document: DocumentContext = Arc::new(RecordingDocument {
            scripts: scripts.clone(),
        });
        dom.provide_root_context(document);
        dom.provide_root_context(Fixture {
            handle: handle.clone(),
            options: UseClipboardOptions {
                announce,
                reset_after_ms: 375,
            },
        });
        dom.rebuild_in_place();
        let clipboard = handle.borrow().expect("mounted clipboard handle");
        for attempt in 1..=2 {
            let write = dom.in_scope(ScopeId::ROOT, || clipboard.copy("  valeur 📋\n"));
            // Calling copy starts the bridge before the returned future is polled.
            assert_eq!(
                scripts
                    .lock()
                    .expect("script log")
                    .iter()
                    .filter(|js| js.as_str() == include_str!("../src/hooks/use_clipboard/write.js"))
                    .count(),
                attempt
            );
            let mut write = std::pin::pin!(write);
            let mut cx = Context::from_waker(Waker::noop());
            assert_eq!(write.as_mut().poll(&mut cx), Poll::Ready(false));
            assert!(!clipboard.is_copied());
        }
        assert!(
            scripts
                .lock()
                .expect("script log")
                .iter()
                .all(|js| js.as_str() != include_str!("../src/hooks/use_clipboard/reset.js"))
        );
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
    let scripts = Arc::new(Mutex::new(Vec::new()));
    let handle = Rc::new(RefCell::new(None));
    let mut dom = VirtualDom::new(copy_control);
    let document: DocumentContext = Arc::new(RecordingDocument {
        scripts: scripts.clone(),
    });
    dom.provide_root_context(document);
    dom.provide_root_context(Fixture {
        handle: handle.clone(),
        options: UseClipboardOptions::default(),
    });
    dom.rebuild_in_place();
    let clipboard = handle.borrow().expect("mounted clipboard handle");
    drop(dom);
    let before = scripts.lock().expect("script log").len();
    let mut write = std::pin::pin!(clipboard.copy("not copied"));
    let mut cx = Context::from_waker(Waker::noop());
    assert_eq!(write.as_mut().poll(&mut cx), Poll::Ready(false));
    assert_eq!(scripts.lock().expect("script log").len(), before);
}
