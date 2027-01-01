use std::cell::{Cell, RefCell};
use std::iter::successors;
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::{Document, Element as DomElement, HtmlElement, MediaQueryList, Window};

use super::bindings::{AttributeObserver, ColorReader, enabled_option, new_observer};
use super::color::{MediaChoice, Rgba, choose};

const OWNER_ATTRIBUTE: &str = "data-astryx-media-owner";
const MODE_ATTRIBUTE: &str = "data-astryx-media-mode";
const MEDIA_ATTRIBUTE: &str = "data-astryx-media";
const COLOR_SCHEME_QUERY: &str = "(prefers-color-scheme: dark)";

pub(super) fn use_browser_mode(
    id: String,
    mode: &'static str,
    fallback: &'static str,
) -> EventHandler<MountedEvent> {
    let mut owner = use_signal(|| None::<DomElement>);
    let active = use_hook(|| Rc::new(RefCell::new(None::<Controller>)));
    let cleanup = Rc::clone(&active);
    use_drop(move || {
        let previous = cleanup.borrow_mut().take();
        drop(previous);
    });
    use_effect(use_reactive(&(mode, fallback), move |(mode, fallback)| {
        let root = owner.read().clone().filter(|node| {
            mode == "auto" && node.get_attribute(OWNER_ATTRIBUTE).as_deref() == Some(id.as_str())
        });
        let mut active = active.borrow_mut();
        if let Some((root, current)) = root.as_ref().zip(active.as_ref())
            && root == &current.frame.measurement.root
        {
            current.update_fallback(fallback);
            return;
        }
        drop(active.take());
        *active = root.and_then(|root| Controller::new(root, fallback));
    }));
    use_callback(move |event: MountedEvent| {
        owner.set(event.data().downcast::<DomElement>().cloned());
    })
}

struct Controller {
    frame: Rc<Frame>,
    observer: AttributeObserver,
    scheme: MediaQueryList,
    schedule: Closure<dyn Fn()>,
}

impl Controller {
    fn new(root: DomElement, fallback: &'static str) -> Option<Self> {
        let surface = root.parent_element()?;
        let document = root.owner_document()?;
        let window = document.default_view()?;
        let colors = ColorReader::new(&document, &window);
        let scheme = window.match_media(COLOR_SCHEME_QUERY).ok()??;
        let frame = Rc::new(Frame::new(Measurement {
            root,
            surface,
            document,
            window,
            colors,
            fallback: Cell::new(fallback),
            pending: Cell::new(None),
        }));
        let on_change = Rc::clone(&frame);
        let schedule = Closure::<dyn Fn()>::own_aborting(move || on_change.schedule());
        let observer = new_observer(
            &frame.measurement.window,
            schedule.as_js_value().unchecked_ref(),
        )
        .ok()?;
        let controller = Self {
            frame,
            observer,
            scheme,
            schedule,
        };
        controller.subscribe().ok()?;
        controller.frame.measurement.measure();
        Some(controller)
    }

    fn subscribe(&self) -> Result<(), JsValue> {
        let measurement = &self.frame.measurement;
        let options = enabled_option("attributes")?;
        for node in ancestors(&measurement.surface) {
            self.observer.observe(&node, &options)?;
        }
        let callback = self.schedule.as_js_value().unchecked_ref();
        self.scheme
            .add_event_listener_with_callback("change", callback)?;
        measurement
            .window
            .add_event_listener_with_callback("resize", callback)?;
        measurement
            .surface
            .add_event_listener_with_callback("transitionend", callback)?;
        Ok(())
    }

    fn update_fallback(&self, fallback: &'static str) {
        if self.frame.measurement.fallback.replace(fallback) != fallback {
            self.frame.schedule();
        }
    }
}

impl Drop for Controller {
    fn drop(&mut self) {
        let measurement = &self.frame.measurement;
        if let Some(frame) = measurement.pending.take() {
            let _ = measurement.window.cancel_animation_frame(frame);
        }
        self.observer.disconnect();
        let callback = self.schedule.as_js_value().unchecked_ref();
        let _ = self
            .scheme
            .remove_event_listener_with_callback("change", callback);
        let _ = measurement
            .window
            .remove_event_listener_with_callback("resize", callback);
        let _ = measurement
            .surface
            .remove_event_listener_with_callback("transitionend", callback);
        let root = &measurement.root;
        // The virtual DOM may not write the next explicit value when it equals the old fallback.
        if root.is_connected()
            && let Some(mode @ ("off" | "dark" | "light")) =
                root.get_attribute(MODE_ATTRIBUTE).as_deref()
        {
            apply(root, mode);
        }
    }
}

struct Frame {
    measurement: Rc<Measurement>,
    callback: Closure<dyn Fn()>,
}

impl Frame {
    fn new(measurement: Measurement) -> Self {
        let measurement = Rc::new(measurement);
        let on_frame = Rc::clone(&measurement);
        let callback = Closure::<dyn Fn()>::own_aborting(move || on_frame.measure());
        Self {
            measurement,
            callback,
        }
    }

    fn schedule(&self) {
        if self.measurement.pending.get().is_none() {
            let frame = self
                .measurement
                .window
                .request_animation_frame(self.callback.as_js_value().unchecked_ref());
            self.measurement.pending.set(frame.ok());
        }
    }
}

struct Measurement {
    root: DomElement,
    surface: DomElement,
    document: Document,
    window: Window,
    colors: Option<ColorReader>,
    fallback: Cell<&'static str>,
    pending: Cell<Option<i32>>,
}

impl Measurement {
    fn measure(&self) {
        self.pending.set(None);
        if self.root.is_connected()
            && self.root.get_attribute(MODE_ATTRIBUTE).as_deref() == Some("auto")
        {
            let mode = match self.pick() {
                Some(MediaChoice::Off) => "off",
                Some(MediaChoice::Dark) => "dark",
                Some(MediaChoice::Light) => "light",
                None => self.fallback.get(),
            };
            apply(&self.root, mode);
        }
    }

    fn pick(&self) -> Option<MediaChoice> {
        let colors = self.colors.as_ref()?;
        let background = self.backdrop(colors)?;
        // A sibling probe resolves tokens in the surface's scope, not in the measured override.
        let probe: HtmlElement = self.document.create_element("span").ok()?.unchecked_into();
        probe.set_hidden(true);
        self.surface.append_child(&probe).ok()?;
        let inks = [
            "var(--color-text-primary)",
            "var(--color-on-dark)",
            "var(--color-on-light)",
        ]
        .map(|token| {
            probe.style().set_property("color", token).ok()?;
            let style = self.window.get_computed_style(&probe).ok()??;
            colors.parse(&style.get_property_value("color").ok()?)
        });
        probe.remove();
        choose(background, inks)
    }

    fn backdrop(&self, colors: &ColorReader) -> Option<[f64; 3]> {
        let mut layers: Vec<Rgba> = Vec::new();
        for node in ancestors(&self.surface) {
            let style = self.window.get_computed_style(&node).ok()??;
            if style.get_property_value("background-image").ok()? != "none" {
                return None;
            }
            if let Some(color) = colors.parse(&style.get_property_value("background-color").ok()?) {
                if color.alpha == 1.0 {
                    return Some(
                        layers
                            .into_iter()
                            .rev()
                            .fold(color.rgb, |base, top| top.over(base)),
                    );
                }
                if color.alpha > 0.0 {
                    layers.push(color);
                }
            }
        }
        None
    }
}

fn ancestors(surface: &DomElement) -> impl Iterator<Item = DomElement> {
    successors(Some(surface.clone()), |node| node.parent_element())
}

fn apply(root: &DomElement, mode: &str) {
    if mode == "off" {
        let _ = root.remove_attribute(MEDIA_ATTRIBUTE);
    } else if root.get_attribute(MEDIA_ATTRIBUTE).as_deref() != Some(mode) {
        let _ = root.set_attribute(MEDIA_ATTRIBUTE, mode);
    }
}
