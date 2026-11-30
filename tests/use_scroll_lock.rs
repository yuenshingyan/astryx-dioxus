use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::use_scroll_lock;

#[path = "../examples/showcase/use_scroll_lock.rs"]
mod showcase;

use self::showcase::UseScrollLockExamples;

fn locked() -> Element {
    use_scroll_lock(true);
    page()
}

fn unlocked() -> Element {
    use_scroll_lock(false);
    page()
}

fn page() -> Element {
    rsx! { main { "Page content" } }
}

#[test]
fn lock_state_adds_no_server_rendered_markup() {
    for app in [locked as fn() -> Element, unlocked, page] {
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        assert_eq!(render(&dom), "<main>Page content</main>");
    }
}

#[test]
fn mobile_menu_example_starts_closed_with_named_navigation() {
    fn example() -> Element {
        rsx! { UseScrollLockExamples {} }
    }
    let mut dom = VirtualDom::new(example);
    dom.rebuild_in_place();
    let html = render(&dom);
    assert!(html.contains("Full-screen Mobile Menu"), "{html}");
    assert!(html.contains("aria-haspopup=\"dialog\""), "{html}");
    assert!(html.contains("data-open=\"false\""), "{html}");
    assert!(html.contains("<nav aria-label=\"Site menu\""), "{html}");
    for target in ["products", "pricing", "customers", "support"] {
        assert!(
            html.contains(&format!("href=\"#scroll-lock-menu-{target}\"")),
            "{html}"
        );
    }
}
