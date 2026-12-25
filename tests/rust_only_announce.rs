use std::cell::Cell;
use std::rc::Rc;

use dioxus::core::{AttributeValue, Mutation};
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;

use astryx_dioxus::{
    AnnouncePoliteness, UseAnnounceOptions, use_announce, use_announce_with_options,
};

#[test]
fn imperative_hooks_do_not_inject_live_regions_on_native_renderers() {
    let calls = Rc::new(Cell::new(0));
    let mut dom = VirtualDom::new_with_props(
        |calls: Rc<Cell<usize>>| {
            let announce = use_announce("save");
            let urgent =
                use_announce_with_options("save", UseAnnounceOptions { has_replace: true });
            let attributes = vec![Attribute::new(
                "onclick",
                AttributeValue::listener(move |_: Event<PlatformEventData>| {
                    announce.call("Saved".to_owned());
                    urgent.announce_with_politeness("Offline", AnnouncePoliteness::Assertive);
                    urgent.announce("");
                    calls.set(calls.get() + 1);
                }),
                None,
                false,
            )];
            rsx! {
                button { id: "save", ..attributes, "Save" }
            }
        },
        calls.clone(),
    );
    let mutations = dom.rebuild_to_vec();
    let button = mutations
        .edits
        .iter()
        .find_map(|edit| match edit {
            Mutation::NewEventListener { name, id } if *name == "click" => Some(*id),
            _ => None,
        })
        .expect("save click listener");
    let before = dioxus_ssr::render(&dom);
    dom.runtime().handle_event(
        "click",
        Event::new(Rc::new(PlatformEventData::new(Box::new(()))), true).into_any(),
        button,
    );
    assert_eq!(calls.get(), 1);
    let after = dioxus_ssr::render(&dom);
    assert_eq!(before, after);
    assert!(after.contains("id=\"save\""), "{after}");
    assert!(after.contains(">Save</button>"), "{after}");
    for unexpected in ["aria-live", "live-region", "Saved", "Offline"] {
        assert!(
            !after.contains(unexpected),
            "unexpected {unexpected}: {after}"
        );
    }
}
