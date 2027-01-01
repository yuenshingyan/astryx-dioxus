use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use wasm_bindgen::closure::Closure;
use wasm_bindgen::prelude::wasm_bindgen;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Array, Reflect};
use web_sys::{Document, Element, EventTarget, HtmlElement, KeyboardEvent, Node, Window};

use super::host::{
    Sheet, bounds, closest, computed, contains, event_element, focus, has_rects, keyboard_event,
    matches, number, property,
};
use super::sheet_gestures::DragExit;
use crate::motion::animator::browser::{CallOptions, EngineOptions, Motion, MotionEngine};
use crate::motion::animator::{PartialValues, Property};
use crate::motion::resolve_motion::{SpringMove, resolve_move_timing};
use crate::motion::theme_tempo::theme_tempo;
use crate::motion::uikit::springs::{register_springs_table, springs};
use crate::utils::input_stream::{InputListenerOptions, InputSubscription};
use crate::utils::shared_resize_observer::{ResizeBox, ResizeObservation};

const NATIVE_TAB_STOP: &str = "a[href],button,input:not([type=hidden]),select,textarea,iframe,summary,[tabindex],[contenteditable=true],audio[controls],video[controls]";
const COMPOSITE: &str = "[aria-haspopup],[aria-activedescendant],[role=menu],[role=listbox],[role=grid],[role=tree],[role=tablist],[role=toolbar],[role=combobox]";
const EDITABLE: &str = "textarea:not([readonly]),[contenteditable=true],input:not([readonly]):is(:not([type]),[type=text],[type=search],[type=password],[type=email],[type=url],[type=tel],[type=number])";

pub(super) struct PanelElements {
    panel: HtmlElement,
    body: HtmlElement,
    handle: Element,
    content: Element,
}

impl PanelElements {
    pub(super) fn from_host(host: &Element) -> Result<Self, JsValue> {
        let missing = || JsValue::from_str("BottomSheet panel markup is incomplete");
        let panel = host.first_element_child().ok_or_else(missing)?;
        let handle = panel.first_element_child().ok_or_else(missing)?;
        let body = handle.next_element_sibling().ok_or_else(missing)?;
        let content = body.first_element_child().ok_or_else(missing)?;
        // These elements are the component's own HTML divs, possibly in an iframe.
        Ok(Self {
            panel: panel.unchecked_into(),
            handle,
            body: body.unchecked_into(),
            content,
        })
    }
}

pub(super) struct Panel {
    pub(super) element: HtmlElement,
    pub(super) handle: Element,
    pub(super) body: HtmlElement,
    content: Element,
    owner: Weak<Sheet>,
    drag_exit: RefCell<Option<ReleaseMotion>>,
    viewport: Option<EventTarget>,
    entry_timer: Cell<Option<i32>>,
    restore_timer: Cell<Option<i32>>,
    keyboard_frame: Cell<Option<i32>>,
    keyboard_focus: RefCell<Option<Element>>,
    clear_entry_callback: Closure<dyn Fn()>,
    restore_callback: Closure<dyn Fn()>,
    keyboard_callback: Closure<dyn Fn()>,
}

impl Panel {
    pub(super) fn new(elements: PanelElements, view: &Window, owner: &Weak<Sheet>) -> Self {
        let entry = owner.clone();
        let restore = owner.clone();
        let keyboard = owner.clone();
        let viewport = property(view.as_ref(), "visualViewport");
        Self {
            element: elements.panel,
            body: elements.body,
            handle: elements.handle,
            content: elements.content,
            owner: owner.clone(),
            drag_exit: RefCell::new(None),
            viewport: viewport.is_object().then(|| viewport.unchecked_into()),
            entry_timer: Cell::new(None),
            restore_timer: Cell::new(None),
            keyboard_frame: Cell::new(None),
            keyboard_focus: RefCell::new(None),
            clear_entry_callback: Closure::own_aborting(move || {
                if let Some(sheet) = entry.upgrade() {
                    sheet.panel.clear_entry(&sheet.view);
                }
            }),
            restore_callback: Closure::own_aborting(move || {
                if let Some(sheet) = restore.upgrade() {
                    sheet.panel.restore_timer.set(None);
                    sheet.panel.update_overflow(&sheet);
                }
            }),
            keyboard_callback: Closure::own_aborting(move || {
                if let Some(sheet) = keyboard.upgrade() {
                    sheet.panel.sync_keyboard(&sheet);
                }
            }),
        }
    }

    pub(super) fn start_drag_exit(
        &self,
        sheet: &Sheet,
        exit: DragExit,
        had_focus: bool,
        return_from: Weak<Sheet>,
    ) -> Result<(), JsValue> {
        register_springs_table().map_err(|error| JsValue::from_str(&error.to_string()))?;
        let table = springs().map_err(|error| JsValue::from_str(&error.to_string()))?;
        let spring = Reflect::get(table.as_ref(), &"sheetDismissSwipe".into())?;
        let shown = (viewport_height(&sheet.view) - bounds(&self.element).top()).max(0.0);
        let timing = resolve_move_timing(
            &spring,
            SpringMove {
                from: 0.0,
                to: exit.distance,
                velocity: exit.velocity,
                epsilon: Property::Y.threshold(),
            },
            Some(exit.distance.min(shown)),
            || {
                let style = sheet.view.get_computed_style(&self.element).ok().flatten();
                theme_tempo(style.as_ref())
            },
        )
        .map_err(|error| JsValue::from_str(&error.to_string()))?;
        let engine = MotionEngine::new(
            Some(&self.element),
            EngineOptions {
                initial: vertical(exit.translation),
                ..EngineOptions::default()
            },
        )?;
        let fade = sheet
            .write_scrim_fade(&timing)
            .then(|| FadeAdoption::new(sheet));
        let is_current = Rc::new(Cell::new(true));
        self.drag_exit.replace(Some(ReleaseMotion {
            engine: engine.clone(),
            fade: fade.clone(),
            is_current: is_current.clone(),
        }));
        let owner = self.owner.clone();
        let is_start_current = is_current.clone();
        engine
            .start(
                Motion::Animate {
                    targets: vertical(exit.translation + exit.distance),
                    velocities: vertical(exit.velocity),
                    spring: Some(spring),
                },
                CallOptions::default(),
                Box::new(move |start| {
                    if is_start_current.get()
                        && let Some(fade) = fade
                    {
                        fade.start.set(start * 1000.0);
                        fade.adopt();
                    }
                }),
                Box::new(move |_| {
                    if is_current.get()
                        && let Some(sheet) = owner.upgrade()
                    {
                        sheet.finish_drag_exit(had_focus, return_from);
                    }
                }),
            )
            .map(|_| ())
    }

    pub(super) fn is_drag_exiting(&self) -> bool {
        self.drag_exit.borrow().is_some()
    }

    pub(super) fn cancel_drag_exit(&self) {
        drop(self.drag_exit.take());
    }

    pub(super) fn owns_focus(&self, sheet: &Sheet, node: Option<&Element>) -> bool {
        node.is_some_and(|node| {
            closest(node, "dialog").as_ref() == Some(&sheet.root)
                && closest(node, "[popover]")
                    .is_none_or(|popover| !contains(&self.body, Some(&popover)))
        })
    }

    pub(super) fn update_overflow(&self, sheet: &Sheet) {
        if sheet.presentation().is_some() && !sheet.is_exiting() {
            let index = if self.body.scroll_height() > self.body.client_height() + 1 {
                0
            } else {
                -1
            };
            if self.body.tab_index() != index {
                self.body.set_tab_index(index);
            }
        }
    }

    fn first_stop(&self, sheet: &Sheet) -> Option<Element> {
        descendants(&self.content, NATIVE_TAB_STOP).find(|node| {
            self.is_focus_candidate(sheet, node)
                && number(node.as_ref(), "tabIndex") >= 0.0
                && computed(&sheet.view, node, "visibility") == "visible"
        })
    }

    fn is_focus_candidate(&self, sheet: &Sheet, node: &Element) -> bool {
        self.owns_focus(sheet, Some(node))
            && !matches(node, ":disabled")
            && closest(node, "[inert],[hidden]").is_none()
            && has_rects(node)
    }

    fn may_delegate(&self, sheet: &Sheet, node: &Element) -> bool {
        matches(node, "a[href],button")
            && closest(node, COMPOSITE).is_none()
            && !descendants(&self.content, "*").any(|scroller| {
                self.owns_focus(sheet, Some(&scroller))
                    && scroller.compare_document_position(node) & Node::DOCUMENT_POSITION_FOLLOWING
                        != 0
                    && (matches(&scroller, "[data-scroll-viewport],.astryx-scrollable-area")
                        || (scroller.scroll_height() > scroller.client_height() + 1
                            && allows_scroll(&sheet.view, &scroller, "overflow-y"))
                        || (scroller.scroll_width() > scroller.client_width() + 1
                            && allows_scroll(&sheet.view, &scroller, "overflow-x")))
            })
    }

    fn clear_entry(&self, view: &Window) {
        if let Some(timer) = self.entry_timer.take() {
            view.clear_timeout_with_handle(timer);
        }
    }

    fn tab(&self, sheet: &Sheet, event: &KeyboardEvent) {
        self.clear_entry(&sheet.view);
        if event.default_prevented() || event.key() != "Tab" || self.body.tab_index() != 0 {
            return;
        }
        let Some(first) = self
            .first_stop(sheet)
            .filter(|first| self.may_delegate(sheet, first))
        else {
            return;
        };
        if !event.shift_key() {
            self.entry_timer.set(
                sheet
                    .view
                    .set_timeout_with_callback_and_timeout_and_arguments_0(
                        self.clear_entry_callback.as_ref().unchecked_ref(),
                        0,
                    )
                    .ok(),
            );
        } else if event_element(event).as_ref() == Some(&first) {
            self.body.set_tab_index(-1);
            if let Some(timer) = self.restore_timer.take() {
                sheet.view.clear_timeout_with_handle(timer);
            }
            self.restore_timer.set(
                sheet
                    .view
                    .set_timeout_with_callback_and_timeout_and_arguments_0(
                        self.restore_callback.as_ref().unchecked_ref(),
                        0,
                    )
                    .ok(),
            );
            if self.restore_timer.get().is_none() {
                self.update_overflow(sheet);
            }
        }
    }

    fn body_focus(&self, sheet: &Sheet) {
        let was_tab_entry = self.entry_timer.get().is_some();
        self.clear_entry(&sheet.view);
        if was_tab_entry && self.body.tab_index() == 0 {
            let first = self
                .first_stop(sheet)
                .filter(|first| self.may_delegate(sheet, first));
            focus(first.as_ref());
        }
    }

    pub(super) fn focus_initial(&self, sheet: &Sheet) {
        self.clear_entry(&sheet.view);
        for preferred in descendants(&self.content, "[data-autofocus]") {
            if self.is_focus_candidate(sheet, &preferred) {
                focus(Some(&preferred));
                if sheet.doc.active_element().as_ref() == Some(&preferred) {
                    break;
                }
            }
        }
        self.update_keyboard(sheet);
    }

    pub(super) fn update_keyboard(&self, sheet: &Sheet) {
        if sheet.is_attached() && self.keyboard_frame.get().is_none() {
            self.keyboard_frame.set(
                sheet
                    .view
                    .request_animation_frame(self.keyboard_callback.as_ref().unchecked_ref())
                    .ok(),
            );
        }
    }

    fn sync_keyboard(&self, sheet: &Sheet) {
        self.keyboard_frame.set(None);
        let Some(viewport) = self.viewport.as_ref().filter(|viewport| {
            sheet.presentation().is_some()
                && !sheet.is_exiting()
                && sheet.attr_is("data-height", "tall")
                && sheet.gestures.is_expanded()
                && sheet.can_interact()
                && number(viewport.as_ref(), "scale") == 1.0
        }) else {
            self.clear_keyboard_inset();
            self.keyboard_focus.take();
            return;
        };
        let layout_height = viewport_height(&sheet.view);
        let visual_height = number(viewport.as_ref(), "height");
        let offset = number(viewport.as_ref(), "offsetTop");
        let overlap = (layout_height - visual_height - offset).max(0.0);
        let active = sheet.doc.active_element();
        let mut keyboard_focus = self.keyboard_focus.borrow_mut();
        if active
            .as_ref()
            .is_some_and(|node| self.owns_focus(sheet, Some(node)) && matches(node, EDITABLE))
        {
            *keyboard_focus = active.clone();
        } else if overlap == 0.0
            || keyboard_focus
                .as_ref()
                .is_none_or(|node| !node.is_connected())
        {
            *keyboard_focus = None;
        }
        let Some(field) = keyboard_focus
            .clone()
            .filter(|_| layout_height - visual_height >= 80.0)
        else {
            drop(keyboard_focus);
            self.clear_keyboard_inset();
            return;
        };
        drop(keyboard_focus);
        let value = format!("{overlap}px");
        let style = self.body.style();
        if style
            .get_property_value("--_sheet-keyboard")
            .ok()
            .as_deref()
            != Some(&value)
        {
            let _ = style.set_property("--_sheet-keyboard", &value);
        }
        let rect = bounds(&field);
        let upper = bounds(&self.handle).bottom().max(offset) + 12.0;
        let lower = bounds(&self.body).bottom().min(visual_height + offset) - 12.0;
        if lower <= upper {
            return;
        }
        let is_active = active.as_ref() == Some(&field);
        let delta = if rect.height() > lower - upper && is_active {
            rect.top() - upper
        } else if rect.bottom() > lower {
            rect.bottom() - lower
        } else if is_active && rect.top() < upper {
            rect.top() - upper
        } else {
            return;
        };
        let _ = Reflect::set(
            self.body.as_ref(),
            &"scrollTop".into(),
            &(number(self.body.as_ref(), "scrollTop") + delta).into(),
        );
    }

    fn clear_keyboard_inset(&self) {
        let _ = self.body.style().remove_property("--_sheet-keyboard");
    }

    pub(super) fn cancel_work(&self, view: &Window) {
        if let Some(frame) = self.keyboard_frame.take() {
            let _ = view.cancel_animation_frame(frame);
        }
        if let Some(timer) = self.restore_timer.take() {
            view.clear_timeout_with_handle(timer);
        }
        self.clear_entry(view);
        self.clear_keyboard_inset();
        self.keyboard_focus.take();
    }
}

fn vertical(value: f64) -> PartialValues {
    [None, Some(value), None, None, None, None]
}

struct ReleaseMotion {
    engine: MotionEngine,
    fade: Option<Rc<FadeAdoption>>,
    is_current: Rc<Cell<bool>>,
}

impl Drop for ReleaseMotion {
    fn drop(&mut self) {
        // Disposal settles engine callbacks too; a cancelled release must not
        // complete the host's new presentation or a later motion.
        self.is_current.set(false);
        if let Some(fade) = &self.fade {
            fade.cancel();
        }
        let _ = self.engine.dispose(false);
    }
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(extends = Document)]
    type AnimationDocument;
    #[wasm_bindgen(method, structural, catch, js_name = getAnimations)]
    fn animations(this: &AnimationDocument) -> Result<Array, JsValue>;
}

/// A CSS backdrop transition can be created after the panel's first frame.
/// Adopt the animator's actual start clock, including its compositor delay.
struct FadeAdoption {
    view: Window,
    doc: Document,
    root: Element,
    start: Cell<f64>,
    remaining: Cell<u8>,
    frame: Cell<Option<i32>>,
    callback: Closure<dyn Fn()>,
}

impl FadeAdoption {
    fn new(sheet: &Sheet) -> Rc<Self> {
        Rc::new_cyclic(|owner: &Weak<Self>| {
            let owner = owner.clone();
            Self {
                view: sheet.view.clone(),
                doc: sheet.doc.clone(),
                root: sheet.root.clone(),
                start: Cell::new(0.0),
                remaining: Cell::new(3),
                frame: Cell::new(None),
                callback: Closure::own_aborting(move || {
                    if let Some(fade) = owner.upgrade() {
                        fade.frame.set(None);
                        fade.adopt();
                    }
                }),
            }
        })
    }

    fn adopt(&self) {
        let fades = self
            .doc
            .unchecked_ref::<AnimationDocument>()
            .animations()
            .ok()
            .into_iter()
            .flat_map(|animations| animations.iter().collect::<Vec<_>>())
            .filter(|animation| {
                let effect = property(animation, "effect");
                if property(&effect, "target") != JsValue::from(self.root.clone())
                    || property(animation, "transitionProperty")
                        .as_string()
                        .as_deref()
                        != Some("opacity")
                {
                    return false;
                }
                // This is a clearing transition, not the drag's preceding fade.
                let effect = effect.unchecked_ref::<KeyframeEffect>();
                effect.keyframes().ok().is_some_and(|frames| {
                    let last = frames.get(frames.length().saturating_sub(1));
                    let opacity = property(&last, "opacity");
                    opacity.as_f64() == Some(0.0) || opacity.as_string().as_deref() == Some("0")
                })
            })
            .collect::<Vec<_>>();
        let backdrop = fades.iter().rev().find(|animation| {
            property(&property(animation, "effect"), "pseudoElement")
                .as_string()
                .as_deref()
                == Some("::backdrop")
        });
        let fade = backdrop.or_else(|| {
            fades.iter().rev().find(|animation| {
                let pseudo = property(&property(animation, "effect"), "pseudoElement");
                pseudo.is_null()
                    || pseudo.is_undefined()
                    || pseudo.as_string().as_deref() == Some("")
            })
        });
        if let Some(fade) = fade {
            let _ = Reflect::set(fade, &"startTime".into(), &self.start.get().into());
        } else if self.remaining.get() > 0 {
            self.remaining.set(self.remaining.get() - 1);
            self.frame.set(
                self.view
                    .request_animation_frame(self.callback.as_ref().unchecked_ref())
                    .ok(),
            );
        }
    }

    fn cancel(&self) {
        if let Some(frame) = self.frame.take() {
            let _ = self.view.cancel_animation_frame(frame);
        }
    }
}

impl Drop for FadeAdoption {
    fn drop(&mut self) {
        self.cancel();
    }
}

#[wasm_bindgen]
extern "C" {
    type KeyframeEffect;
    #[wasm_bindgen(method, structural, catch, js_name = getKeyframes)]
    fn keyframes(this: &KeyframeEffect) -> Result<Array, JsValue>;
}

pub(super) struct PanelBindings {
    _listeners: Vec<InputSubscription>,
    _resize: Option<ResizeObservation>,
}

impl PanelBindings {
    pub(super) fn attach(sheet: &Rc<Sheet>) -> Result<Self, JsValue> {
        let panel = &sheet.panel;
        let options = InputListenerOptions::default();
        let mut listeners = vec![
            sheet.listen(&sheet.root, "keydown", options, |sheet, event| {
                if let Some(event) = keyboard_event(&event)
                    && sheet.panel.owns_focus(sheet, event_element(event).as_ref())
                {
                    sheet.panel.tab(sheet, event);
                }
            })?,
            sheet.listen(&sheet.doc, "keydown", options, |sheet, event| {
                if let Some(event) = keyboard_event(&event)
                    && !sheet.panel.owns_focus(sheet, event_element(event).as_ref())
                    && sheet.can_interact()
                {
                    sheet.panel.tab(sheet, event);
                }
            })?,
            sheet.listen(&sheet.doc, "pointerdown", options, |sheet, _| {
                sheet.panel.clear_entry(&sheet.view)
            })?,
            sheet.listen(&panel.body, "focus", options, |sheet, _| {
                sheet.panel.body_focus(sheet)
            })?,
            sheet.listen(&sheet.view, "resize", options, |sheet, _| sheet.measure())?,
        ];
        for name in ["focusin", "focusout"] {
            listeners.push(sheet.listen(&sheet.root, name, options, |sheet, _| {
                sheet.panel.update_keyboard(sheet)
            })?);
        }
        if let Some(viewport) = &panel.viewport {
            for name in ["resize", "scroll"] {
                listeners.push(sheet.listen(viewport, name, options, |sheet, _| {
                    sheet.panel.update_keyboard(sheet)
                })?);
            }
        }
        listeners.extend(sheet.gestures.listeners(sheet)?);
        let owner = Rc::downgrade(sheet);
        let resize = ResizeObservation::new(&sheet.view, move |_| {
            if let Some(sheet) = owner.upgrade() {
                sheet.measure();
            }
        });
        if let Some(resize) = &resize {
            resize.observe(&panel.body, ResizeBox::Content);
            resize.observe(&panel.content, ResizeBox::Content);
        }
        Ok(Self {
            _listeners: listeners,
            _resize: resize,
        })
    }
}

pub(super) fn allows_scroll(view: &Window, node: &Element, property_name: &str) -> bool {
    let value = computed(view, node, property_name);
    value.contains("auto") || value.contains("scroll")
}

pub(super) fn viewport_height(view: &Window) -> f64 {
    view.inner_height()
        .ok()
        .and_then(|height| height.as_f64())
        .unwrap_or_default()
}

pub(super) fn descendants(root: &Element, selector: &str) -> impl Iterator<Item = Element> + use<> {
    root.query_selector_all(selector)
        .ok()
        .into_iter()
        .flat_map(|nodes| {
            (0..nodes.length())
                .filter_map(move |index| nodes.item(index).map(JsCast::unchecked_into))
        })
}
