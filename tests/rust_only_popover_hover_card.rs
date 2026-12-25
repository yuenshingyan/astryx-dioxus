use dioxus::core::consume_context_from_scope;
use dioxus::prelude::*;
use dioxus_ssr::render;

use astryx_dioxus::{
    HoverCardEvents, HoverCardHandle, HoverCardOptions, HoverCardRenderProps, Popover,
    PopoverAlignment, PopoverTriggerRenderProps, use_hover_card_with_events,
};

#[derive(Clone)]
struct Preview {
    card: HoverCardHandle,
    requests: Signal<Vec<bool>>,
    visibility_events: Signal<u32>,
    is_controlled: Signal<bool>,
}

fn preview_app() -> Element {
    let is_controlled = use_signal(|| false);
    let mut requests = use_signal(Vec::new);
    let mut visibility_events = use_signal(|| 0);
    let card = use_hover_card_with_events(
        HoverCardOptions {
            is_open: is_controlled().then_some(false),
            on_open_change: Some(EventHandler::new(move |next| requests.write().push(next))),
            ..Default::default()
        },
        HoverCardEvents {
            on_show: Some(EventHandler::new(move |()| *visibility_events.write() += 1)),
            on_hide: Some(EventHandler::new(move |()| *visibility_events.write() += 1)),
        },
    );
    use_context_provider(|| Preview {
        card: card.clone(),
        requests,
        visibility_events,
        is_controlled,
    });
    rsx! {
        button { id: card.r#ref().to_owned(), "aria-describedby": card.described_by().to_owned(), "Preview" }
        {card.render_hover_card(rsx! { strong { "Project summary" } })}
    }
}

#[test]
fn imperative_preview_requests_do_not_override_control_or_report_browser_visibility() {
    let mut dom = VirtualDom::new(preview_app);
    dom.rebuild_in_place();
    let mut preview: Preview = dom
        .in_runtime(|| consume_context_from_scope(ScopeId::APP))
        .unwrap();
    assert!(render(&dom).contains("data-open=\"false\""));

    dom.in_runtime(|| {
        preview.card.show();
        preview.card.show();
    });
    dom.render_immediate_to_vec();
    assert!(render(&dom).contains("data-open=\"true\""));
    assert_eq!(&*preview.requests.peek(), &[true]);

    dom.in_runtime(|| {
        preview.card.hide();
        preview.card.hide();
    });
    dom.render_immediate_to_vec();
    assert!(render(&dom).contains("data-open=\"false\""));
    assert_eq!(&*preview.requests.peek(), &[true, false]);

    dom.in_runtime(|| preview.is_controlled.set(true));
    dom.render_immediate_to_vec();
    dom.in_runtime(|| {
        preview.card.show();
        preview.card.hide();
    });
    dom.render_immediate_to_vec();
    let html = render(&dom);
    assert!(html.contains("data-hover-controlled=\"true\""), "{html}");
    assert!(html.contains("data-open=\"false\""), "{html}");
    assert_eq!(&*preview.requests.peek(), &[true, false]);
    assert_eq!(*preview.visibility_events.peek(), 0);
}

#[test]
fn preview_render_props_and_popover_share_alignment_without_changing_ssr_hosting() {
    let mut dom = VirtualDom::new(|| {
        let card =
            use_hover_card_with_events(HoverCardOptions::default(), HoverCardEvents::default());
        let alignment = PopoverAlignment::End;
        rsx! {
            Popover {
                alignment, is_open: true, label: "Preferences",
                trigger: move |props: PopoverTriggerRenderProps| rsx! {
                    button { id: props.anchor_id, "aria-controls": props.controls,
                        "aria-expanded": props.is_expanded.to_string(), onclick: props.onclick,
                        "Preferences"
                    }
                },
                content: rsx! {
                    p {
                        button { id: card.r#ref().to_owned(), "aria-describedby": card.described_by().to_owned(), "About these settings" }
                        {card.render_hover_card_with_props(rsx! { article { "Supplementary details" } }, HoverCardRenderProps {
                            alignment: Some(alignment), ..Default::default()
                        })}
                    }
                },
            }
        }
    });
    dom.rebuild_in_place();
    let html = render(&dom);
    assert_eq!(html.matches("data-alignment=\"end\"").count(), 2, "{html}");
    assert_eq!(html.matches("popover=\"manual\"").count(), 2, "{html}");
    assert!(html.contains("aria-expanded=\"true\""), "{html}");
    assert!(
        html.contains("data-popover-trigger-mode=\"explicit\""),
        "{html}"
    );
    let (_, host) = html.split_once("<template ").expect("inert preview host");
    let (host, _) = host.split_once("</template>").expect("closed preview host");
    assert!(
        host.contains("<article>Supplementary details</article>"),
        "{html}"
    );
}
