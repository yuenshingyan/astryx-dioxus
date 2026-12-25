use std::cell::Cell;
use std::rc::Rc;

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{Outline, OutlineItem};

#[derive(Clone)]
struct Props {
    callbacks: Rc<Cell<usize>>,
    active_id: Option<String>,
}

fn outline(props: Props) -> Element {
    let callbacks = props.callbacks;
    let on_active = Rc::clone(&callbacks);
    let on_start = Rc::clone(&callbacks);
    let scroll_container = use_signal(|| None::<MountedEvent>);
    rsx! {
        Outline {
            label: "Documentation contents",
            items: vec![
                OutlineItem { id: String::new(), label: "Not a destination".into(), level: 2 },
                OutlineItem { id: "intro".into(), label: "Introduction".into(), level: 2 },
                OutlineItem { id: "café#api".into(), label: "API".into(), level: 3 },
            ],
            active_id: props.active_id,
            offset: 40.0,
            scroll_container_ref: ReadSignal::from(scroll_container),
            has_scroll_on_click: false,
            on_active_id_change: move |_| on_active.set(on_active.get() + 1),
            on_navigate_start: move |_| on_start.set(on_start.get() + 1),
            on_navigate_end: move |_| callbacks.set(callbacks.get() + 1),
        }
    }
}

fn render_outline(active_id: Option<&str>) -> (String, usize) {
    let callbacks = Rc::new(Cell::new(0));
    let mut dom = VirtualDom::new_with_props(
        outline,
        Props {
            callbacks: Rc::clone(&callbacks),
            active_id: active_id.map(str::to_owned),
        },
    );
    dom.rebuild_in_place();
    (render(&dom), callbacks.get())
}

fn current_link(html: &str) -> &str {
    html.split("<a ")
        .filter_map(|link| link.split_once('>'))
        .map(|(attributes, _)| attributes)
        .find(|attributes| attributes.contains("aria-current=\"location\""))
        .expect("a current location link")
}

#[test]
fn unresolved_mount_renders_first_valid_destination_without_callbacks() {
    let (html, callbacks) = render_outline(None);
    assert_eq!(callbacks, 0);
    assert!(html.contains("aria-label=\"Documentation contents\""));
    assert!(html.contains("data-astryx-outline-owner="));
    assert!(html.contains("data-astryx-outline-id=\"intro\""));
    assert!(!html.contains("Not a destination"));
    assert_eq!(html.matches("aria-current=\"location\"").count(), 1);
    assert!(current_link(&html).contains("href=\"#intro\""));
    assert!(html.contains("--astryx-outline-active-row: 0"));
}

#[test]
fn controlled_render_uses_the_supplied_destination_without_callbacks() {
    let (html, callbacks) = render_outline(Some("café#api"));
    assert_eq!(callbacks, 0);
    assert_eq!(html.matches("aria-current=\"location\"").count(), 1);
    assert!(current_link(&html).contains("href=\"#caf%C3%A9%23api\""));
    assert!(html.contains("--astryx-outline-active-row: 1"));
    assert!(!html.contains("tabindex="));
}
