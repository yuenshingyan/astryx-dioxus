use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;

use astryx_dioxus::{UseListFocus, UseListFocusOptions, use_list_focus};

struct Escape;

impl ModifiersInteraction for Escape {
    fn modifiers(&self) -> Modifiers {
        Modifiers::empty()
    }
}

impl HasKeyboardData for Escape {
    fn key(&self) -> Key {
        Key::Escape
    }

    fn code(&self) -> Code {
        Code::Escape
    }

    fn location(&self) -> Location {
        Location::Standard
    }

    fn is_auto_repeating(&self) -> bool {
        false
    }

    fn is_composing(&self) -> bool {
        false
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[derive(Default)]
struct Probe {
    bindings: RefCell<Option<(UseListFocus, UseListFocus)>>,
    escape_calls: Cell<usize>,
}

fn fixture(probe: Rc<Probe>) -> Element {
    let handler_probe = Rc::clone(&probe);
    let on_escape = use_callback(move |()| {
        handler_probe
            .escape_calls
            .set(handler_probe.escape_calls.get() + 1);
    });
    let open = use_list_focus(UseListFocusOptions {
        on_escape: Some(on_escape),
        ..UseListFocusOptions::default()
    });
    let bounded = use_list_focus(UseListFocusOptions {
        boundary_selector: Some("[role=menu]".into()),
        on_escape: Some(on_escape),
        ..UseListFocusOptions::default()
    });
    probe.bindings.replace(Some((open, bounded)));
    rsx! { div {} }
}

#[test]
fn unmounted_list_does_not_claim_boundary_or_consume_escape() {
    let probe = Rc::new(Probe::default());
    let mut dom = VirtualDom::new_with_props(fixture, Rc::clone(&probe));
    dom.rebuild_in_place();
    let bindings = probe.bindings.borrow();
    let (open, bounded) = bindings.as_ref().expect("fixture rendered its hooks");

    let event = Event::new(Rc::new(KeyboardData::new(Escape)), true);
    assert!(open.owns_event(&event));
    assert!(!bounded.owns_event(&event));
    open.handle_key_down.call(event.clone());
    assert!(event.default_action_enabled());
    bounded.handle_key_down.call(event.clone());
    assert!(event.default_action_enabled());
    assert_eq!(probe.escape_calls.get(), 0);
}
