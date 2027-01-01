use std::cell::{Cell, RefCell};
use std::num::NonZeroUsize;
use std::rc::Rc;

use dioxus::core::queue_effect;
use dioxus::prelude::*;
use wasm_bindgen::{JsCast, JsValue};
use web_sys::js_sys::{Object, Reflect};
use web_sys::{Element as DomElement, HtmlElement, KeyboardEvent as DomKeyEvent};

#[path = "editor.rs"]
mod editor;
#[path = "navigation.rs"]
mod navigation;
#[path = "roving.rs"]
mod roving;

use super::{GridFocusElement, GridFocusNavigation, UseGridFocus, UseGridFocusOptions};
use editor::{defers_to_editor, is_rtl};
use navigation::{Direction, Navigation, Search, clamped_index, for_key};
use roving::{DEFAULT_SELECTOR, MANAGED_SELECTOR, Roving, Targets};

struct GridFocusController {
    root: DomElement,
    is_focusable: Callback<HtmlElement, bool>,
    resolve_target: Callback<HtmlElement, Option<HtmlElement>>,
    on_boundary: Callback<(bool, usize, usize)>,
    columns: Cell<Option<NonZeroUsize>>,
    selector: RefCell<Option<String>>,
    roving: RefCell<Option<Rc<Roving>>>,
}

impl GridFocusController {
    fn configure(self: &Rc<Self>, columns: usize, selector: &str, has_roving: bool) {
        self.columns.set(NonZeroUsize::new(columns));
        self.selector.replace(
            self.root
                .matches(selector)
                .ok()
                .map(|_| selector.to_owned()),
        );
        if !has_roving {
            self.disconnect();
            return;
        }
        if self.roving.borrow().is_none() {
            let owner = Rc::downgrade(self);
            let observation = Roving::new(&self.root, move |_, observer| {
                if let Some(owner) = owner.upgrade()
                    && let Some(roving) = owner.observation()
                    && roving.observes_with(&observer)
                {
                    owner.sync(&roving, None);
                }
            });
            self.roving.replace(observation.map(Rc::new));
        }
        if let Some(roving) = self.observation() {
            self.sync(&roving, None);
        }
    }

    fn observation(&self) -> Option<Rc<Roving>> {
        self.roving.borrow().clone()
    }

    fn disconnect(&self) {
        if let Some(roving) = self.roving.take() {
            roving.stop();
        }
    }

    fn html_prototype(&self) -> Option<Object> {
        let window = self.root.owner_document()?.default_view()?;
        let constructor = Reflect::get(window.as_ref(), &JsValue::from_str("HTMLElement")).ok()?;
        Reflect::get(&constructor, &JsValue::from_str("prototype"))
            .ok()?
            .dyn_into::<Object>()
            .ok()
    }

    fn cells(&self) -> Vec<HtmlElement> {
        let selector = self.selector.borrow();
        let Some(selector) = selector.as_deref() else {
            return Vec::new();
        };
        let managed = self.observation().filter(|_| selector == DEFAULT_SELECTOR);
        // A generic cell must stay in the default query after we stamp -1 on it.
        let query = if managed.is_some() {
            MANAGED_SELECTOR
        } else {
            selector
        };
        let (Ok(nodes), Some(html_prototype)) =
            (self.root.query_selector_all(query), self.html_prototype())
        else {
            return Vec::new();
        };
        (0..nodes.length())
            .filter_map(|index| nodes.item(index))
            .filter(|node| html_prototype.is_prototype_of(node.as_ref()))
            .map(JsCast::unchecked_into::<HtmlElement>)
            .filter(|cell| {
                managed.as_ref().is_none_or(|roving| {
                    cell.matches("button:not([disabled])").unwrap_or(false)
                        || roving.includes_generic_cell(cell)
                })
            })
            .collect()
    }

    fn target(&self, cell: &HtmlElement) -> Option<HtmlElement> {
        self.resolve_target
            .call(cell.clone())
            .filter(|target| cell.contains(Some(target)))
    }

    fn sync(&self, roving: &Roving, preferred: Option<&DomElement>) {
        roving.sync(preferred, || {
            let mut targets = Targets::default();
            for cell in self.cells() {
                if let Some(target) = self.target(&cell) {
                    let is_enabled =
                        targets.get(&target) == Some(&true) || self.is_focusable.call(cell);
                    targets.set(target, is_enabled);
                }
            }
            targets
        });
    }

    fn active(&self) -> Option<DomElement> {
        self.root.owner_document()?.active_element()
    }

    fn active_is(&self, target: &HtmlElement) -> bool {
        self.active()
            .is_some_and(|active| &active == target.unchecked_ref::<DomElement>())
    }

    fn handle_focus(&self) {
        if let Some(roving) = self.observation() {
            let active = self.active();
            self.sync(&roving, active.as_ref());
        }
    }

    fn focus_in(&self, cells: &[HtmlElement], search: Search) -> bool {
        for index in search.indices() {
            let cell = &cells[index];
            if !self.is_focusable.call(cell.clone()) {
                continue;
            }
            let Some(target) = self.target(cell) else {
                continue;
            };
            if let Some(roving) = self.observation().filter(|roving| !roving.owns(&target)) {
                // A recently inserted generic target may not have been stamped yet.
                self.sync(&roving, None);
            }
            // Browser focus synchronously dispatches focusin. Keep no state borrowed here.
            let _ = target.focus();
            if self.active_is(&target) {
                if let Some(roving) = self.observation() {
                    self.sync(&roving, Some(&target));
                }
                return true;
            }
        }
        false
    }

    fn focus_cell(&self, index: i32) -> bool {
        let cells = self.cells();
        let start = clamped_index(index, cells.len());
        self.focus_in(&cells, Search::from(start, Direction::After, cells.len()))
            || self.focus_in(&cells, Search::from(start, Direction::Before, cells.len()))
    }

    fn focus_first(&self) -> bool {
        let cells = self.cells();
        self.focus_in(&cells, Search::from(Some(0), Direction::After, cells.len()))
    }

    fn focus_last(&self) -> bool {
        let cells = self.cells();
        self.focus_in(
            &cells,
            Search::from(cells.len().checked_sub(1), Direction::Before, cells.len()),
        )
    }

    fn handle_key_down(&self, event: &DomKeyEvent) -> bool {
        if event.default_prevented() || event.is_composing() || event.key_code() == 229 {
            return false;
        }
        let (Some(columns), Some(active)) = (self.columns.get(), self.active()) else {
            return false;
        };
        let key = event.key();
        if defers_to_editor(&active, event, &key) {
            return false;
        }
        let cells = self.cells();
        let Some(current) = cells
            .iter()
            .position(|cell| cell.unchecked_ref::<DomElement>() == &active)
            .or_else(|| cells.iter().position(|cell| cell.contains(Some(&active))))
        else {
            return false;
        };
        let is_inline = matches!(key.as_str(), "ArrowRight" | "ArrowLeft");
        let Some(navigation) = for_key(
            &key,
            current,
            cells.len(),
            columns,
            is_inline && is_rtl(&self.root),
            event.ctrl_key() || event.meta_key(),
        ) else {
            return false;
        };
        match navigation {
            Navigation::Arrow { search, column } => {
                let offset = search.offset;
                let is_before = search.direction.is_before();
                if !self.focus_in(&cells, search) {
                    self.on_boundary.call((is_before, column, offset));
                }
            }
            Navigation::Edge(search) => {
                self.focus_in(&cells, search);
            }
            Navigation::Page => {}
        }
        true
    }
}

fn clear(binding: &RefCell<Option<Rc<GridFocusController>>>) {
    let old = binding.borrow_mut().take();
    if let Some(old) = old {
        old.disconnect();
    }
}

pub(super) fn use_controller(options: UseGridFocusOptions) -> UseGridFocus {
    let mounted = use_hook(|| Rc::new(RefCell::new(None::<Rc<GridFocusController>>)));
    let config = (
        options.columns,
        options.cell_selector,
        options.has_roving_tab_index,
    );
    let is_focusable = use_callback(move |element| {
        options
            .is_cell_focusable
            .is_none_or(|check| check.call(GridFocusElement { element }))
    });
    let resolve_target = use_callback(move |element: HtmlElement| match options.get_focus_target {
        None => Some(element),
        Some(resolve) => resolve
            .call(GridFocusElement { element })
            .map(|target| target.element),
    });
    let on_boundary = use_callback(move |(is_before, column, offset)| {
        let callback = if is_before {
            options.on_navigate_before
        } else {
            options.on_navigate_after
        };
        if let Some(callback) = callback {
            callback.call(GridFocusNavigation { column, offset });
        }
    });
    let binding = mounted.clone();
    let mount_config = config.clone();
    let grid_ref = use_callback(move |event: MountedEvent| {
        let data = event.data();
        let Some(root) = data.downcast::<DomElement>() else {
            return;
        };
        clear(&binding);
        let controller = Rc::new(GridFocusController {
            root: root.clone(),
            is_focusable,
            resolve_target,
            on_boundary,
            columns: Cell::default(),
            selector: RefCell::default(),
            roving: RefCell::default(),
        });
        controller.configure(mount_config.0, &mount_config.1, mount_config.2);
        *binding.borrow_mut() = Some(controller);
    });

    let configured = mounted.clone();
    // A caller's predicate can change after a render without a DOM mutation.
    queue_effect(move || {
        let dom = configured.borrow().clone();
        if let Some(dom) = dom {
            dom.configure(config.0, &config.1, config.2);
        }
    });
    let cleanup = mounted.clone();
    use_drop(move || clear(&cleanup));

    let keyboard = mounted.clone();
    let handle_key_down = use_callback(move |event: KeyboardEvent| {
        if !event.default_action_enabled() {
            return;
        }
        let dom = keyboard.borrow().clone();
        let data = event.data();
        if let (Some(dom), Some(native)) = (dom, data.downcast::<DomKeyEvent>())
            && dom.handle_key_down(native)
        {
            let page_callback = match event.key() {
                Key::PageUp => options.on_page_up,
                Key::PageDown => options.on_page_down,
                _ => None,
            };
            event.prevent_default();
            event.stop_propagation();
            if let Some(callback) = page_callback {
                callback.call(event);
            }
        }
    });

    let focus = mounted.clone();
    let handle_focus = use_callback(move |_| {
        let dom = focus.borrow().clone();
        if let Some(dom) = dom {
            dom.handle_focus();
        }
    });
    let indexed = mounted.clone();
    let focus_cell = use_callback(move |index| {
        let dom = indexed.borrow().clone();
        dom.is_some_and(|dom| dom.focus_cell(index))
    });
    let first = mounted.clone();
    let focus_first = use_callback(move |()| {
        let dom = first.borrow().clone();
        dom.is_some_and(|dom| dom.focus_first())
    });
    let focus_last = use_callback(move |()| {
        let dom = mounted.borrow().clone();
        dom.is_some_and(|dom| dom.focus_last())
    });
    UseGridFocus {
        grid_ref,
        handle_key_down,
        handle_focus,
        focus_cell,
        focus_first,
        focus_last,
    }
}
