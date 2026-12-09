use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::Runtime;
use dioxus::prelude::*;

use astryx_dioxus::{TableInfiniteScroll, use_table_infinite_scroll};

type Handles = Rc<RefCell<Vec<TableInfiniteScroll>>>;

fn identity_fixture() -> Element {
    let config = use_signal(|| (true, false, 0u32));
    use_context_provider(|| config);
    let handles = use_context::<Handles>();
    let (has_more, is_loading, revision) = config();
    // A new callback captures each caller revision; neither callback replacement
    // nor controlled availability/loading updates should replace the plugin.
    let plugin = use_table_infinite_scroll(has_more, is_loading, move || async move {
        let _ = revision;
        Ok(())
    });
    handles.borrow_mut().push(plugin);
    rsx! { span { "{revision}" } }
}

#[test]
fn plugin_identity_survives_callback_and_controlled_config_updates() {
    let handles = Handles::default();
    let mut dom = VirtualDom::new(identity_fixture);
    dom.provide_root_context(Rc::clone(&handles));
    dom.rebuild_in_place();
    let mut config = dom.in_runtime(|| {
        Runtime::current()
            .consume_context::<Signal<(bool, bool, u32)>>(ScopeId::APP)
            .expect("fixture publishes caller configuration")
    });
    for next in [
        (true, true, 1),
        (false, true, 2),
        (false, false, 3),
        (true, false, 4),
    ] {
        let previous_renders = handles.borrow().len();
        dom.in_runtime(|| config.set(next));
        dom.render_immediate_to_vec();
        assert!(handles.borrow().len() > previous_renders);
        let handles = handles.borrow();
        assert!(handles.iter().all(|handle| *handle == handles[0]));
    }
}
