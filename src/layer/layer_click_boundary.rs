// Adapted from Astryx Layer/layerClickBoundary.ts at
// 476a3153417dbf75c565f7df05b0784e94ddd59e. Stops framework propagation only.
use dioxus::core::AttributeValue;
use dioxus::html::PlatformEventData;
use dioxus::prelude::*;

use crate::private_attributes::layer_root::layer_root_props;

const BOUNDARY_EVENTS: [&str; 21] = [
    "onclick",
    "onauxclick",
    "ondblclick",
    "oncontextmenu",
    "onmousedown",
    "onmouseup",
    "onmousemove",
    "onmouseover",
    "onmouseout",
    "onpointerdown",
    "onpointerup",
    "onpointermove",
    "onpointerover",
    "onpointerout",
    "onpointercancel",
    "ongotpointercapture",
    "onlostpointercapture",
    "ontouchstart",
    "ontouchmove",
    "ontouchend",
    "ontouchcancel",
];

// Spread after the root's own attributes. As in a property object, the final
// value for an event wins; only callable values run before the boundary stop.
pub(crate) fn layer_click_boundary(own: &[Attribute]) -> Vec<Attribute> {
    layer_click_boundary_with(own, None)
}

pub(crate) fn layer_click_boundary_with(
    own: &[Attribute],
    after_click: Option<EventHandler<Event<PlatformEventData>>>,
) -> Vec<Attribute> {
    let mut props = layer_root_props();
    props.extend(BOUNDARY_EVENTS.into_iter().map(|name| {
        let handler = own
            .iter()
            .rev()
            .find(|attr| attr.name == name)
            .and_then(|attr| {
                if let AttributeValue::Listener(handler) = &attr.value {
                    Some(handler.clone())
                } else {
                    None
                }
            });
        Attribute::new(
            name,
            // HTML listeners receive a platform payload and do their own typed
            // conversion. Forward it unchanged, including shared event metadata.
            AttributeValue::listener(move |event: Event<PlatformEventData>| {
                if let Some(handler) = &handler {
                    handler.call(event.clone().into_any());
                }
                if name == "onclick"
                    && let Some(after_click) = after_click
                {
                    after_click.call(event.clone());
                }
                // Dioxus metadata stops its virtual-tree dispatch. Do not call
                // the platform event's stopPropagation or preventDefault.
                event.stop_propagation();
            }),
            None,
            false,
        )
    }));
    props
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use dioxus::core::AttributeValue;
    use dioxus::html::PlatformEventData;
    use dioxus::prelude::*;

    use super::{BOUNDARY_EVENTS, layer_click_boundary};

    #[test]
    fn every_source_boundary_stops_only_after_its_own_handler() {
        let mut dom = VirtualDom::new(|| {
            for name in BOUNDARY_EVENTS {
                let calls = Rc::new(RefCell::new(Vec::new()));
                let called = calls.clone();
                let own = Attribute::new(
                    name,
                    AttributeValue::listener(move |event: Event<PlatformEventData>| {
                        called.borrow_mut().push(event.propagates());
                        assert!(event.default_action_enabled());
                    }),
                    None,
                    false,
                );
                let props = layer_click_boundary(&[own]);
                assert_eq!(props.len(), 22);
                assert_eq!(
                    props
                        .iter()
                        .filter(|attr| attr.name == "data-astryx-layer-root")
                        .count(),
                    1
                );
                let listener = props
                    .iter()
                    .find(|attr| attr.name == name)
                    .expect("source event");
                let AttributeValue::Listener(listener) = &listener.value else {
                    panic!("event must be a listener");
                };
                let event = Event::new(Rc::new(PlatformEventData::new(Box::new(()))), true);
                listener.call(event.clone().into_any());
                assert_eq!(*calls.borrow(), [true], "{name}");
                assert!(!event.propagates(), "{name}");
                assert!(event.default_action_enabled(), "{name}");
            }
            rsx! { div {} }
        });
        dom.rebuild_in_place();
    }

    #[test]
    fn caller_default_cancellation_is_retained() {
        let mut dom = VirtualDom::new(|| {
            let own = Attribute::new(
                "onclick",
                AttributeValue::listener(|event: Event<PlatformEventData>| {
                    event.prevent_default();
                }),
                None,
                false,
            );
            let props = layer_click_boundary(&[own]);
            let AttributeValue::Listener(listener) = &props
                .iter()
                .find(|attr| attr.name == "onclick")
                .expect("click")
                .value
            else {
                panic!("listener");
            };
            let event = Event::new(Rc::new(PlatformEventData::new(Box::new(()))), true);
            listener.call(event.clone().into_any());
            assert!(!event.propagates());
            assert!(!event.default_action_enabled());
            rsx! { div {} }
        });
        dom.rebuild_in_place();
    }

    #[test]
    fn final_non_callable_own_value_replaces_an_earlier_handler() {
        let mut dom = VirtualDom::new(|| {
            let own = [
                Attribute::new(
                    "onclick",
                    AttributeValue::listener(|_: Event<PlatformEventData>| {
                        panic!("overwritten handler")
                    }),
                    None,
                    false,
                ),
                Attribute::new("onclick", AttributeValue::None, None, false),
            ];
            let props = layer_click_boundary(&own);
            for name in BOUNDARY_EVENTS {
                let AttributeValue::Listener(listener) = &props
                    .iter()
                    .find(|attr| attr.name == name)
                    .expect("source event")
                    .value
                else {
                    panic!("listener");
                };
                let event = Event::new(Rc::new(PlatformEventData::new(Box::new(()))), true);
                listener.call(event.clone().into_any());
                assert!(!event.propagates());
                assert!(event.default_action_enabled());
            }
            rsx! { div {} }
        });
        dom.rebuild_in_place();
    }
}
