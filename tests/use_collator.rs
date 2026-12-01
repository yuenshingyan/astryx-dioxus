#![cfg(not(target_arch = "wasm32"))]

use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{CollatorError, use_collator};

#[test]
fn native_render_reports_unavailable_instead_of_substituting_a_comparator() {
    let mut dom = VirtualDom::new(|| {
        let state = match use_collator(None) {
            Err(CollatorError::Unavailable) => "no Intl runtime",
            Err(CollatorError::ConstructionFailed) => "invalid locale or options",
            Ok(_) => "unexpected collator",
        };
        rsx! { output { "{state}" } }
    });
    dom.rebuild_in_place();
    assert!(render(&dom).contains("<output>no Intl runtime</output>"));
}
