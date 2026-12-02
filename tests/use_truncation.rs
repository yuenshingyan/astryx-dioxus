use dioxus::prelude::*;
use dioxus_ssr::render;

#[path = "../examples/showcase/use_truncation.rs"]
mod showcase;

use showcase::{TruncationExampleCell, TruncationStatusExample};

#[test]
fn caller_supplies_clamp_but_no_tooltip_before_layout() {
    fn app() -> Element {
        rsx! {
            TruncationExampleCell { id: "off", text: "Unclamped", max_lines: 0 }
            TruncationExampleCell { id: "single", text: "One line", max_lines: 1 }
            TruncationExampleCell { id: "multi-four", text: "Several lines", max_lines: 4 }
            TruncationExampleCell { id: "multi-seventeen", text: "Several lines", max_lines: 17 }
            TruncationExampleCell { id: "expanded", text: "Shown in full", max_lines: 4, is_expanded: true }
            TruncationStatusExample {}
        }
    }
    let mut dom = VirtualDom::new(app);
    dom.rebuild_in_place();
    let html = render(&dom);
    let anchor = |id: &str| {
        html.split('<')
            .filter_map(|part| part.split_once('>').map(|(tag, _)| tag))
            .find(|tag| tag.starts_with("span ") && tag.contains(&format!(" id=\"{id}\"")))
            .unwrap_or_else(|| panic!("Missing measured span {id}: {html}"))
    };
    for id in [
        "off",
        "single",
        "multi-four",
        "multi-seventeen",
        "expanded",
        "tx-status",
    ] {
        let tag = anchor(id);
        assert!(tag.contains(&format!("data-astryx-truncation-id=\"{id}\"")));
        assert!(tag.contains("data-hook-state=\"false\""));
        assert!(!tag.contains("tabindex="));
        assert!(!tag.contains("title="));
    }
    assert!(!anchor("off").contains("overflow:hidden"));
    assert!(anchor("single").contains("white-space:nowrap"));
    assert!(anchor("single").contains("text-overflow:ellipsis"));
    for (id, lines) in [("multi-four", 4), ("multi-seventeen", 17)] {
        let tag = anchor(id);
        assert!(tag.contains("display:-webkit-box"));
        assert!(tag.contains("-webkit-box-orient:vertical"));
        assert!(tag.contains("overflow:hidden"));
        assert!(tag.contains(&format!("-webkit-line-clamp:{lines};")));
    }
    for id in ["off", "expanded"] {
        let tag = anchor(id);
        assert!(tag.contains("-webkit-line-clamp:none"));
        assert!(tag.contains("white-space:normal"));
        assert!(tag.contains("overflow:visible"));
    }
    assert!(anchor("tx-status").contains("white-space:nowrap"));
    assert!(anchor("tx-status").contains("role=\"status\""));
    assert!(html.contains(">Ready</span>"));
    assert!(!html.contains("role=\"tooltip\""));
}
