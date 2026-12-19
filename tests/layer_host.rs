use astryx_dioxus::{Dialog, HoverCardOptions, use_hover_card};
use dioxus::prelude::*;
use dioxus_ssr::render;

#[derive(Clone, Copy)]
enum Host {
    Paragraph,
    List,
    Row,
    Select,
}

#[test]
fn rich_hover_content_stays_in_an_inert_template_for_restricted_server_hosts() {
    for host in [Host::Paragraph, Host::List, Host::Row, Host::Select] {
        let mut dom = VirtualDom::new_with_props(
            |host: Host| {
                let card = use_hover_card(HoverCardOptions::default());
                let content = card.render_hover_card(
                    rsx! { div { "data-host-rich": "", button { "Rich action" } } },
                );
                match host {
                    Host::Paragraph => rsx! { p { "Before" {content} "After" } },
                    Host::List => rsx! { ul { {content} } },
                    Host::Row => rsx! { table { tbody { tr { {content} } } } },
                    Host::Select => rsx! { select { {content} } },
                }
            },
            host,
        );
        dom.rebuild_in_place();
        let html = render(&dom);
        let (prefix, rest) = html.split_once("<template ").expect("inert host marker");
        let (template, suffix) = rest.split_once("</template>").expect("complete template");
        assert!(!prefix.contains("data-host-rich"), "{html}");
        assert!(template.contains("data-host-rich"), "{html}");
        assert_eq!(
            template.matches("data-astryx-layer-root").count(),
            1,
            "{html}"
        );
        assert!(template.contains("Rich action"), "{html}");
        assert!(!suffix.contains("data-host-rich"), "{html}");
        assert_eq!(html.matches("<template ").count(), 1, "{html}");
        assert!(!html.contains("popover-open"), "{html}");
    }
}

#[test]
fn a_hover_surface_inside_a_native_dialog_has_no_live_server_portal() {
    let mut dom = VirtualDom::new(|| {
        let card = use_hover_card(HoverCardOptions::default());
        rsx! {
            Dialog { is_open: false, on_open_change: |_| {}, label: "Host owner",
                p { {card.render_hover_card(rsx! { button { "Nested action" } })} }
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("<dialog ").count(), 1, "{html}");
    let dialog = html.split_once("<dialog ").expect("dialog").1;
    let dialog = dialog.split_once("</dialog>").expect("dialog end").0;
    assert!(dialog.contains("<template "), "{html}");
    assert!(dialog.contains("Nested action"), "{html}");
    assert!(!html.contains("aria-modal"), "{html}");
}
