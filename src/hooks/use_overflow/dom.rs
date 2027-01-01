use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{Element as DomElement, HtmlElement, Window};

use super::{UseOverflowBehavior, UseOverflowOptions};
use crate::OverflowCollapseFrom;
use crate::hooks::compute_overflow::fit_single_row;
use crate::hooks::use_overflow::browser::{MutationObservation, children, css_px};
use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};

#[derive(Clone, Copy, PartialEq)]
struct Config {
    item_count: usize,
    gap: f64,
    min_visible_items: usize,
    is_from_start: bool,
    is_observing_parent: bool,
}

#[derive(Clone, Copy)]
enum Mount {
    Container,
    Measure,
}

struct OverflowController {
    view: Window,
    config: Cell<Config>,
    container: RefCell<Option<HtmlElement>>,
    measure: RefCell<Option<HtmlElement>>,
    resize: Option<ResizeObservation>,
    mutations: Option<MutationObservation>,
    frame: Cell<Option<i32>>,
    on_frame: Closure<dyn Fn()>,
    last_count: Cell<Option<usize>>,
    report: Signal<Option<usize>>,
}

impl OverflowController {
    fn new(view: Window, config: Config, report: Signal<Option<usize>>) -> Rc<Self> {
        Rc::new_cyclic(|owner: &Weak<Self>| {
            let resize_owner = owner.clone();
            let resize = ResizeObservation::new(&view, move |_| {
                if let Some(owner) = resize_owner.upgrade() {
                    owner.schedule();
                }
            });
            let mutation_owner = owner.clone();
            let mutations = MutationObservation::new(&view, move || {
                if let Some(owner) = mutation_owner.upgrade() {
                    owner.observe_sizes();
                }
            });
            let frame_owner = owner.clone();
            let on_frame = Closure::own_aborting(move || {
                if let Some(owner) = frame_owner.upgrade() {
                    owner.frame.set(None);
                    owner.update();
                }
            });
            Self {
                view,
                config: Cell::new(config),
                container: RefCell::new(None),
                measure: RefCell::new(None),
                resize,
                mutations,
                frame: Cell::new(None),
                on_frame,
                last_count: Cell::new(None),
                report,
            }
        })
    }

    fn configure(&self, config: Config) {
        let previous = self.config.replace(config);
        if previous.is_observing_parent != config.is_observing_parent {
            self.observe_sizes();
        } else {
            self.schedule();
        }
    }

    fn attach(&self, mount: Mount, host: HtmlElement) {
        match mount {
            Mount::Container => *self.container.borrow_mut() = Some(host),
            Mount::Measure => {
                if let Some(mutations) = &self.mutations {
                    mutations.disconnect();
                    mutations.observe_children(&host);
                }
                *self.measure.borrow_mut() = Some(host);
            }
        }
        self.observe_sizes();
    }

    fn observe_sizes(&self) {
        if let Some(resize) = &self.resize {
            resize.disconnect();
            if let Some(container) = &*self.container.borrow() {
                if let Some(parent) = self.parent(container) {
                    resize.observe(&parent, ResizeBox::Content);
                } else {
                    resize.observe(container, ResizeBox::Border);
                }
            }
            if let Some(measure) = &*self.measure.borrow() {
                for child in children(measure) {
                    resize.observe(&child, ResizeBox::Border);
                }
            }
        }
        self.schedule();
    }

    fn parent(&self, container: &HtmlElement) -> Option<DomElement> {
        if self.config.get().is_observing_parent {
            container.parent_element()
        } else {
            None
        }
    }

    fn schedule(&self) {
        if self.frame.get().is_some()
            || self.container.borrow().is_none()
            || self.measure.borrow().is_none()
        {
            return;
        }
        self.frame.set(
            self.view
                .request_animation_frame(self.on_frame.as_js_value().unchecked_ref())
                .ok(),
        );
    }

    fn update(&self) {
        let container = self.container.borrow();
        let measure = self.measure.borrow();
        let (Some(container), Some(measure)) = (container.as_ref(), measure.as_ref()) else {
            return;
        };
        let available = if let Some(parent) = self.parent(container) {
            let Ok(Some(style)) = self.view.get_computed_style(&parent) else {
                return;
            };
            f64::from(parent.client_width())
                - css_px(&style, "padding-left")
                - css_px(&style, "padding-right")
        } else {
            f64::from(container.offset_width())
        };
        let config = self.config.get();
        let indicator = measure.last_element_child().filter(|child| {
            measure.child_element_count() as usize > config.item_count
                && child.has_attribute("data-overflow-indicator")
        });
        let offset_width = |child: DomElement| {
            child
                .dyn_ref::<HtmlElement>()
                .map_or(f64::NAN, |element| f64::from(element.offset_width()))
        };
        let widths: Vec<_> = children(measure)
            .take(config.item_count)
            .map(offset_width)
            .collect();
        let count = fit_single_row(
            &widths,
            available,
            config.gap,
            indicator
                .as_ref()
                .and_then(|child| child.dyn_ref::<HtmlElement>())
                .map_or(0.0, |element| f64::from(element.offset_width())),
            config.min_visible_items,
            config.is_from_start,
        );
        let next = Some(count);
        let mut report = self.report;
        if self.last_count.replace(next) != next && *report.peek() != next {
            report.set(next);
        }
    }
}

impl Drop for OverflowController {
    fn drop(&mut self) {
        if let Some(frame) = self.frame.take() {
            let _ = self.view.cancel_animation_frame(frame);
        }
    }
}

fn mount(
    event: MountedEvent,
    binding: &RefCell<Option<Rc<OverflowController>>>,
    report: Signal<Option<usize>>,
    config: Config,
    target: Mount,
) {
    let data = event.data();
    let Some(host) = data
        .downcast::<DomElement>()
        .and_then(|element| element.dyn_ref::<HtmlElement>())
    else {
        return;
    };
    let Some(view) = host.owner_document().and_then(|doc| doc.default_view()) else {
        return;
    };
    let mut binding = binding.borrow_mut();
    let controller = binding.get_or_insert_with(|| OverflowController::new(view, config, report));
    controller.configure(config);
    controller.attach(target, host.clone());
}

pub(super) fn use_controller(
    item_count: usize,
    options: UseOverflowOptions,
) -> (
    EventHandler<MountedEvent>,
    EventHandler<MountedEvent>,
    usize,
) {
    let count = use_signal(|| None);
    let binding = use_hook(|| Rc::new(RefCell::new(None)));
    let gap = if options.gap.is_finite() && options.gap >= 0.0 {
        options.gap
    } else {
        0.0
    };
    let config = Config {
        item_count,
        gap,
        min_visible_items: options.min_visible_items,
        is_from_start: options.collapse_from == OverflowCollapseFrom::Start,
        is_observing_parent: options.behavior == UseOverflowBehavior::ObserveParent,
    };
    let container = binding.clone();
    let container_ref = use_callback(move |event| {
        mount(event, &container, count, config, Mount::Container);
    });
    let measure = binding.clone();
    let measure_ref = use_callback(move |event| {
        mount(event, &measure, count, config, Mount::Measure);
    });
    let configured = binding.clone();
    use_effect(use_reactive(&config, move |config| {
        if let Some(controller) = configured.borrow().as_ref() {
            controller.configure(config);
        }
    }));
    use_drop(move || {
        binding.borrow_mut().take();
    });

    let visible_count = count()
        .unwrap_or(item_count)
        .clamp(options.min_visible_items.min(item_count), item_count);
    (container_ref, measure_ref, visible_count)
}
