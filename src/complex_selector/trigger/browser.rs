use std::cell::RefCell;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{Element, HtmlElement, PointerEvent};

use crate::tooltip::feedback::{FeedbackTooltip, FeedbackTooltipConfig};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription, listen_input};

pub(crate) fn use_trigger(
    id: &str,
    control_box: Option<&str>,
    tooltip: Option<&str>,
    is_status: bool,
) -> EventHandler<MountedEvent> {
    let mounted = use_hook(|| Rc::new(RefCell::new(None::<Element>)));
    let controller = use_hook(|| Rc::new(RefCell::new(None::<TriggerBinding>)));
    let mut revision = use_signal(|| 0_u64);
    let config = (
        id.to_owned(),
        control_box.map(str::to_owned),
        tooltip.map(str::to_owned),
        is_status,
    );
    let mount_node = mounted.clone();
    let active = controller.clone();
    use_effect(use_reactive(
        &config,
        move |(id, control_box, tooltip, is_status)| {
            let _ = revision();
            let previous = active.borrow_mut().take();
            drop(previous);
            if control_box.is_none() && tooltip.is_none() {
                return;
            }
            let node = mount_node.borrow().clone();
            if let Some(node) = node {
                let binding =
                    TriggerBinding::mount(&node, id, control_box.as_deref(), tooltip, is_status);
                *active.borrow_mut() = binding;
            }
        },
    ));
    use_drop(move || {
        let previous = controller.borrow_mut().take();
        drop(previous);
    });
    EventHandler::new(move |event: MountedEvent| {
        *mounted.borrow_mut() = event.data().downcast::<Element>().cloned();
        revision += 1;
    })
}

struct TriggerBinding {
    _padding: Option<InputSubscription>,
    _tooltip_click: Option<InputSubscription>,
    _tooltip: Option<Rc<FeedbackTooltip>>,
}

impl TriggerBinding {
    fn mount(
        node: &Element,
        id: String,
        control_box: Option<&str>,
        tooltip: Option<String>,
        is_status: bool,
    ) -> Option<Self> {
        let document = node.owner_document()?;
        let padding = control_box
            .and_then(|id| document.get_element_by_id(id))
            .and_then(|control_box| {
                listen_input(
                    &control_box,
                    "click",
                    {
                        let control_box = control_box.clone();
                        let node = node.clone();
                        move |event| {
                            if event
                                .target()
                                .and_then(|target| target.dyn_into::<Element>().ok())
                                .as_ref()
                                == Some(&control_box)
                                && !event.default_prevented()
                            {
                                // A native click uses the same cancelable path as activating the button.
                                event.stop_propagation();
                                if node.get_attribute("aria-disabled").as_deref() != Some("true")
                                    && let Some(button) = node.dyn_ref::<HtmlElement>()
                                {
                                    button.click();
                                }
                            }
                            Ok(())
                        }
                    },
                    InputListenerOptions::default(),
                )
                .ok()
            });
        let tooltip = tooltip
            .filter(|_| {
                document
                    .get_element_by_id(&format!("{id}-tooltip"))
                    .is_some()
            })
            .and_then(|text| {
                // This is tooltip interest only; a custom Button retains its own press record.
                FeedbackTooltip::attach(
                    node,
                    FeedbackTooltipConfig {
                        id,
                        text: Some(text),
                        is_icon_only: false,
                        is_disabled: false,
                        should_always_count_focus: false,
                    },
                    None,
                )
                .map(Rc::new)
            });
        let tooltip_click = tooltip.as_ref().and_then(|tooltip| {
            let tooltip = Rc::downgrade(tooltip);
            listen_input(
                node,
                "click",
                move |event| {
                    if let Some(tooltip) = tooltip.upgrade()
                        && (is_status
                            || event
                                .dyn_ref::<PointerEvent>()
                                .is_some_and(|pointer| pointer.pointer_type() == "touch"))
                        && !tooltip.is_open()
                    {
                        tooltip.preview();
                    }
                    Ok(())
                },
                InputListenerOptions::default(),
            )
            .ok()
        });
        Some(Self {
            _padding: padding,
            _tooltip_click: tooltip_click,
            _tooltip: tooltip,
        })
    }
}
