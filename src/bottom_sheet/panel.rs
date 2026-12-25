use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use wasm_bindgen::closure::Closure;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::Reflect;
use web_sys::{Element, EventTarget, HtmlElement, KeyboardEvent, Node, Window};

use super::host::{
    Sheet, bounds, closest, computed, contains, event_element, focus, has_rects, keyboard_event,
    matches, number, property,
};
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
