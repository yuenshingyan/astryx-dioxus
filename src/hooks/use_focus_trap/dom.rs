use std::cell::RefCell;
use std::rc::Rc;
use std::thread_local;

use dioxus::prelude::*;
use web_sys::{Document, Element as DomElement, Event as DomEvent, EventTarget, KeyboardEvent};

use self::focus::{
    Descendants, active_element, ancestors, contains, focus, is_event_inside, is_focusable,
    keyboard_event, matches, shadow_scopes, tab_stops,
};
use self::listeners::{Listener, Timer};
use super::{UseFocusTrap, UseFocusTrapOptions};
use crate::layer::{
    EscapeBehavior, LayerDismissal, dispatch_layer_escape_keydown, use_layer_depth,
};

mod focus;
mod listeners;

thread_local! {
    static ACTIVE_ROOTS: RefCell<Vec<DomElement>> = const { RefCell::new(Vec::new()) };
}

struct ActiveRoot(DomElement);

impl ActiveRoot {
    fn register(root: &DomElement) -> Self {
        ACTIVE_ROOTS.with_borrow_mut(|roots| roots.push(root.clone()));
        Self(root.clone())
    }
}

impl Drop for ActiveRoot {
    fn drop(&mut self) {
        ACTIVE_ROOTS.with_borrow_mut(|roots| {
            if let Some(index) = roots.iter().position(|root| root == &self.0) {
                roots.swap_remove(index);
            }
        });
    }
}

struct PendingTab {
    target: DomElement,
    origin: DomElement,
    _timer: Timer,
}

struct Activation {
    opener: Option<DomElement>,
    has_focused_inside: bool,
    root_registration: ActiveRoot,
    listeners: Vec<Listener>,
}

struct FocusTrapController {
    root: DomElement,
    doc: Document,
    dismissal: RefCell<LayerDismissal>,
    activation: RefCell<Option<Activation>>,
    pending_tab: RefCell<Option<PendingTab>>,
}

impl FocusTrapController {
    fn new(root: DomElement, on_escape: EventHandler<()>) -> Option<Self> {
        let doc = root.owner_document()?;
        let container = root.clone();
        let owner = doc.clone();
        let dismissal = LayerDismissal::new(
            move || {
                active_element(&owner, &shadow_scopes(&container))
                    .is_some_and(|active| contains(&container, &active))
            },
            move || on_escape.call(()),
        );
        Some(Self {
            root,
            doc,
            dismissal: RefCell::new(dismissal),
            activation: RefCell::new(None),
            pending_tab: RefCell::new(None),
        })
    }

    fn active_element(&self) -> Option<DomElement> {
        let mut scopes = shadow_scopes(&self.root);
        ACTIVE_ROOTS.with_borrow(|roots| {
            scopes.extend(
                roots
                    .iter()
                    .filter(|root| *root != &self.root)
                    .flat_map(shadow_scopes),
            );
        });
        active_element(&self.doc, &scopes)
    }

    fn set_options(self: &Rc<Self>, is_active: bool, has_escape: bool, depth: usize) {
        if !is_active {
            self.deactivate();
            return;
        }
        if self.activation.borrow().is_none() {
            self.activate();
        }
        self.dismissal.borrow_mut().set_options(
            &self.root,
            has_escape && self.activation.borrow().is_some(),
            depth,
            EscapeBehavior::Close,
        );
    }

    fn activate(self: &Rc<Self>) {
        let opener = self.active_element();
        let has_focused_inside = opener
            .as_ref()
            .is_some_and(|opener| contains(&self.root, opener));
        let Some(listeners) = self.listen() else {
            return;
        };
        *self.activation.borrow_mut() = Some(Activation {
            opener,
            has_focused_inside,
            root_registration: ActiveRoot::register(&self.root),
            listeners,
        });
    }

    fn deactivate(&self) {
        self.dismissal
            .borrow_mut()
            .set_options(&self.root, false, 0, EscapeBehavior::Close);
        let activation = self.activation.borrow_mut().take();
        self.clear_pending_tab();
        let Some(Activation {
            opener,
            has_focused_inside,
            root_registration,
            listeners,
        }) = activation
        else {
            return;
        };
        // Restoration can synchronously fire focus listeners in a parent trap.
        drop(listeners);
        drop(root_registration);
        if !has_focused_inside {
            return;
        }
        let may_restore = self.active_element().is_none_or(|active| {
            self.doc
                .body()
                .is_some_and(|body| AsRef::<DomElement>::as_ref(&body) == &active)
                || self.doc.document_element().as_ref() == Some(&active)
                || contains(&self.root, &active)
        });
        if may_restore && let Some(opener) = opener {
            focus(&opener);
        }
    }

    fn listen(self: &Rc<Self>) -> Option<Vec<Listener>> {
        let doc: &EventTarget = self.doc.as_ref();
        let mut listeners = vec![
            self.listen_on(doc, "keydown", false, Self::on_key_down)?,
            self.listen_on(doc, "focusin", true, |trap, event| trap.on_focus_in(event))?,
            self.listen_on(doc, "pointerdown", true, |trap, _| trap.clear_pending_tab())?,
        ];
        for scope in shadow_scopes(&self.root) {
            // Focus moves between controls in one shadow tree need not reach
            // the document (both ends retarget to the same host).
            let target: &EventTarget = scope.root.as_ref();
            listeners.push(self.listen_on(target, "focusin", true, |trap, event| {
                trap.on_focus_in(event)
            })?);
            listeners.push(self.listen_on(target, "keydown", false, |trap, event| {
                if !event.composed() {
                    trap.on_key_down(event.clone());
                    // This event cannot reach the document listener.
                    if let Some(key) = keyboard_event(event) {
                        dispatch_layer_escape_keydown(&key);
                    }
                }
            })?);
        }
        Some(listeners)
    }

    fn listen_on(
        self: &Rc<Self>,
        target: &EventTarget,
        name: &'static str,
        is_capture: bool,
        callback: impl Fn(&Rc<Self>, DomEvent) + 'static,
    ) -> Option<Listener> {
        let trap = Rc::downgrade(self);
        Listener::bind(target, name, is_capture, move |event| {
            if let Some(trap) = trap.upgrade() {
                callback(&trap, event);
            }
        })
    }

    fn focus_first(&self) -> bool {
        self.doc.default_view().is_some_and(|view| {
            Descendants::new(&self.root)
                .any(|node| is_focusable(&node.element, &view) && focus(&node.element))
        })
    }

    fn clear_pending_tab(&self) {
        self.pending_tab.borrow_mut().take();
    }

    fn on_focus_in(&self, event: DomEvent) {
        let pending = self.pending_tab.borrow_mut().take();
        let is_inside = event.composed_path().includes(self.root.as_ref(), 0)
            || self
                .active_element()
                .is_some_and(|active| is_event_inside(&event, &self.root, &active));
        if is_inside {
            if let Some(activation) = self.activation.borrow_mut().as_mut() {
                activation.has_focused_inside = true;
            }
        } else if let Some(pending) = pending {
            // Do not hold state across focus(): it dispatches focusin synchronously.
            if !focus(&pending.target) {
                focus(&pending.origin);
            }
        }
    }

    fn on_key_down(self: &Rc<Self>, event: DomEvent) {
        let Some(event) = keyboard_event(event) else {
            return;
        };
        let key = event.key();
        if key != "Tab" && key != "Escape" {
            return;
        }
        self.clear_pending_tab();
        if key == "Escape" || event.default_prevented() || self.activation.borrow().is_none() {
            return;
        }
        let Some(active) = self.active_element() else {
            return;
        };
        if !contains(&self.root, &active) || !is_event_inside(&event, &self.root, &active) {
            return;
        }
        // Nested focus contexts own Tab; the shared Layer stack owns Escape.
        let has_inner_owner = ancestors(&active)
            .take_while(|ancestor| ancestor != &self.root)
            .any(|ancestor| {
                // An open native dialog supplies its own focus context, even
                // if it does not itself use this hook.
                matches(&ancestor, "dialog[open]")
                    || ACTIVE_ROOTS.with_borrow(|roots| roots.contains(&ancestor))
            });
        if has_inner_owner {
            return;
        }
        if !event.ctrl_key() && !event.meta_key() {
            self.loop_tab(&event, active);
        }
    }

    fn loop_tab(self: &Rc<Self>, event: &KeyboardEvent, active: DomElement) {
        let Some(view) = self.doc.default_view() else {
            return;
        };
        let elements: Vec<_> = Descendants::new(&self.root).collect();
        let stops = tab_stops(&elements, &active, &view);
        let (Some(&first), Some(&last)) = (stops.first(), stops.last()) else {
            event.prevent_default();
            return;
        };
        let is_backward = event.shift_key();
        let (boundary, target) = if is_backward {
            (first, last)
        } else {
            (last, first)
        };
        let is_at_edge = active == *boundary.1
            || active == self.root
            || (!stops.iter().any(|(_, stop)| **stop == active)
                && elements
                    .iter()
                    .position(|node| node.element == active)
                    .is_some_and(|index| {
                        if is_backward {
                            index < boundary.0
                        } else {
                            index > boundary.0
                        }
                    }));
        if is_at_edge && focus(target.1) {
            event.prevent_default();
            return;
        }
        if self.activation.borrow().is_none() {
            return;
        }
        // Let the browser choose the interior stop. Recover only during this
        // Tab's default action, not on a later pointer or programmatic move.
        let trap = Rc::downgrade(self);
        if let Some(timer) = Timer::start(view, move || {
            if let Some(trap) = trap.upgrade() {
                trap.clear_pending_tab();
            }
        }) {
            *self.pending_tab.borrow_mut() = Some(PendingTab {
                target: target.1.clone(),
                origin: active,
                _timer: timer,
            });
        }
    }
}

pub(super) fn use_controller(options: UseFocusTrapOptions) -> UseFocusTrap {
    let on_escape = use_callback(move |()| {
        if let Some(callback) = options.on_escape {
            callback.call(());
        }
    });
    let mounted = use_hook(|| Rc::new(RefCell::new(None::<Rc<FocusTrapController>>)));
    let config = (
        options.is_active,
        options.on_escape.is_some(),
        use_layer_depth(),
    );

    let binding = mounted.clone();
    let container_ref = use_callback(move |event: MountedEvent| {
        let data = event.data();
        let Some(root) = data.downcast::<DomElement>() else {
            return;
        };
        let current = binding.borrow().clone();
        if let Some(current) = current.filter(|current| current.root == *root) {
            current.set_options(config.0, config.1, config.2);
            return;
        }
        let old = binding.borrow_mut().take();
        if let Some(old) = old {
            old.deactivate();
        }
        if let Some(dom) = FocusTrapController::new(root.clone(), on_escape).map(Rc::new) {
            dom.set_options(config.0, config.1, config.2);
            *binding.borrow_mut() = Some(dom);
        }
    });

    let configured = mounted.clone();
    use_effect(use_reactive(
        &config,
        move |(is_active, has_escape, depth)| {
            let dom = configured.borrow().clone();
            if let Some(dom) = dom {
                dom.set_options(is_active, has_escape, depth);
            }
        },
    ));

    let cleanup = mounted.clone();
    use_drop(move || {
        let dom = cleanup.borrow_mut().take();
        if let Some(dom) = dom {
            dom.deactivate();
        }
    });

    let focus_first = use_callback(move |()| {
        let dom = mounted.borrow().clone();
        dom.is_some_and(|dom| {
            // Capture the opener even if the caller runs before our post-render effect.
            dom.set_options(config.0, config.1, config.2);
            dom.focus_first()
        })
    });

    UseFocusTrap {
        container_ref,
        focus_first,
    }
}
