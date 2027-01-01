use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use dioxus::prelude::*;
use web_sys::{Element as DomElement, Window};

use super::OverflowMeasurement;
use super::browser::{MutationObservation, children, css_px, rect_width};
use super::list_fit::fit_list;
use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};

struct ListObserver {
    root: DomElement,
    measure: DomElement,
    visible: DomElement,
    view: Window,
    resize: Option<ResizeObservation>,
    mutations: Option<MutationObservation>,
    previous: Cell<Option<OverflowMeasurement>>,
    report: Signal<Option<OverflowMeasurement>>,
}

impl ListObserver {
    fn new(root: DomElement, report: Signal<Option<OverflowMeasurement>>) -> Option<Rc<Self>> {
        let measure = root
            .query_selector(":scope > .astryx-overflow-list__measure")
            .ok()??;
        let visible = root
            .query_selector(":scope > .astryx-overflow-list__row")
            .ok()??;
        let view = root.owner_document()?.default_view()?;
        let observer = Rc::new_cyclic(|owner: &Weak<Self>| {
            let measure_owner = owner.clone();
            let resize = ResizeObservation::new(&view, move |_| {
                if let Some(owner) = measure_owner.upgrade() {
                    owner.update();
                }
            });
            let mutation_owner = owner.clone();
            let mutations = MutationObservation::new(&view, move || {
                if let Some(owner) = mutation_owner.upgrade() {
                    owner.observe_sizes();
                }
            });
            Self {
                root,
                measure,
                visible,
                view,
                resize,
                mutations,
                previous: Cell::new(None),
                report,
            }
        });
        if let Some(mutations) = &observer.mutations {
            mutations.observe_attributes(
                &observer.root,
                &[
                    "data-min",
                    "data-max",
                    "data-collapse",
                    "data-overflow-revision",
                    "style",
                ],
            );
            mutations.observe_children(&observer.measure);
        }
        observer.observe_sizes();
        Some(observer)
    }

    fn observe_sizes(&self) {
        if let Some(resize) = &self.resize {
            resize.disconnect();
            resize.observe(&self.visible, ResizeBox::Content);
            for child in children(&self.measure) {
                resize.observe(&child, ResizeBox::Content);
            }
        }
        self.update();
    }

    fn update(&self) {
        let Ok(Some(style)) = self.view.get_computed_style(&self.visible) else {
            return;
        };
        let mut nodes: Vec<_> = children(&self.measure).collect();
        let indicator = if nodes
            .last()
            .is_some_and(|node| node.has_attribute("data-overflow-indicator"))
        {
            nodes.pop().as_ref().map(rect_width)
        } else {
            None
        };
        let widths: Vec<_> = nodes.iter().map(rect_width).collect();
        let attr = |name: &str| {
            self.root
                .get_attribute(name)
                .and_then(|value| value.parse().ok())
        };
        let count = fit_list(
            &widths,
            css_px(&style, "width"),
            css_px(&style, "column-gap"),
            indicator,
            attr("data-min").unwrap_or_default(),
            attr("data-max").unwrap_or(widths.len()),
            self.root.get_attribute("data-collapse").as_deref() == Some("start"),
        );
        let next = Some((count, attr("data-overflow-revision").unwrap_or_default()));
        let mut report = self.report;
        if self.previous.replace(next) != next && *report.peek() != next {
            report.set(next);
        }
    }
}

pub(super) fn use_controller(
    id: String,
) -> (
    ReadSignal<Option<OverflowMeasurement>>,
    EventHandler<MountedEvent>,
) {
    let measurement = use_signal(|| None);
    let binding = use_hook(|| Rc::new(RefCell::new(None::<Rc<ListObserver>>)));
    let mounted = binding.clone();
    let mount = use_callback(move |event: MountedEvent| {
        let data = event.data();
        let Some(root) = data.downcast::<DomElement>().filter(|root| root.id() == id) else {
            return;
        };
        mounted.borrow_mut().take();
        *mounted.borrow_mut() = ListObserver::new(root.clone(), measurement);
    });
    use_drop(move || {
        binding.borrow_mut().take();
    });
    (measurement.into(), mount)
}
