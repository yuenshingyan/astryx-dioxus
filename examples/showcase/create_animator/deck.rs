//! The playing-card recipe is shared by the standalone fixture and showcase.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use wasm_bindgen::{JsCast, JsValue, closure::Closure};
use web_sys::js_sys::futures::spawn_local;
use web_sys::{Document, Event, EventTarget, HtmlElement, PointerEvent};

use astryx_dioxus::{AnimatorHandle, AnimatorOptions, AnimatorValues, create_animator};

const DECK: [(&str, &str); 4] = [
    ("A♠", "Ace of spades"),
    ("K♥", "King of hearts"),
    ("Q♣", "Queen of clubs"),
    ("J♦", "Jack of diamonds"),
];
const THROW_SPEED: f64 = 1000.0;
const MIN_THROW: f64 = 1600.0;

pub(crate) struct Listener {
    target: EventTarget,
    name: &'static str,
    callback: Closure<dyn FnMut(Event)>,
}

impl Listener {
    pub(crate) fn add(
        target: &EventTarget,
        name: &'static str,
        callback: impl FnMut(Event) + 'static,
    ) -> Result<Self, JsValue> {
        let callback = Closure::<dyn FnMut(Event)>::own_aborting(callback);
        target.add_event_listener_with_callback(name, callback.as_ref().unchecked_ref())?;
        Ok(Self {
            target: target.clone(),
            name,
            callback,
        })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        let _ = self
            .target
            .remove_event_listener_with_callback(self.name, self.callback.as_ref().unchecked_ref());
    }
}

pub(crate) fn document() -> Result<Document, JsValue> {
    web_sys::window()
        .and_then(|view| view.document())
        .ok_or_else(|| JsValue::from_str("No document for the animator fixture"))
}

pub(crate) fn node(document: &Document, id: &str) -> Result<HtmlElement, JsValue> {
    document
        .get_element_by_id(id)
        .and_then(|node| node.dyn_into().ok())
        .ok_or_else(|| JsValue::from_str(&format!("Missing HTML element #{id}")))
}

pub(crate) struct Deck {
    state: Rc<State>,
    _listeners: Vec<Listener>,
}

struct State {
    animator: AnimatorHandle,
    card: HtmlElement,
    status: HtmlElement,
    top: Cell<usize>,
    is_live: Cell<bool>,
    is_discarding: Cell<bool>,
    drag: RefCell<Option<Drag>>,
}

struct Drag {
    pointer: i32,
    origin: (f64, f64),
    samples: Vec<(f64, f64, f64)>,
}

enum Release {
    Button,
    Throw { x: f64, y: f64 },
}

impl Deck {
    pub(crate) fn mount() -> Result<Self, JsValue> {
        let document = document()?;
        let table = node(&document, "factory-table")?;
        let button = node(&document, "factory-discard")?;
        let card: HtmlElement = document.create_element("div")?.dyn_into()?;
        let status: HtmlElement = document.create_element("div")?.dyn_into()?;
        card.set_text_content(Some(DECK[0].0));
        card.set_attribute("role", "img")?;
        card.set_attribute("aria-label", DECK[0].1)?;
        card.set_attribute("style", "width:120px;height:170px;display:grid;place-items:center;font:bold 40px system-ui,sans-serif;border-radius:var(--radius-container);background-color:var(--color-background-surface);color:var(--color-text-primary);box-shadow:0 2px 8px var(--color-shadow);touch-action:none;cursor:grab;user-select:none")?;
        status.set_attribute("aria-live", "polite")?;
        status.set_attribute("style", "position:absolute;width:1px;height:1px;overflow:hidden;clip-path:inset(50%);white-space:nowrap")?;
        let animator = create_animator().map_err(animator_error)?;
        let state = Rc::new(State {
            animator,
            card,
            status,
            top: Cell::new(0),
            is_live: Cell::new(true),
            is_discarding: Cell::new(false),
            drag: RefCell::new(None),
        });
        let mut deck = Self {
            state,
            _listeners: Vec::new(),
        };
        table.append_child(&deck.state.card)?;
        table.append_child(&deck.state.status)?;
        deck.state
            .animator
            .attach(Some(&deck.state.card))
            .map_err(animator_error)?;
        for (name, listener) in [
            ("pointerdown", State::down as fn(&Rc<State>, PointerEvent)),
            ("pointermove", State::moved),
            ("pointerup", State::up),
            ("pointercancel", State::cancel),
        ] {
            let state = deck.state.clone();
            let callback = Listener::add(deck.state.card.as_ref(), name, move |event| {
                if let Ok(pointer) = event.dyn_into() {
                    listener(&state, pointer);
                }
            })?;
            deck._listeners.push(callback);
        }
        let state = deck.state.clone();
        deck._listeners
            .push(Listener::add(button.as_ref(), "click", move |_| {
                State::discard(&state, Release::Button)
            })?);
        Ok(deck)
    }
}

impl Drop for Deck {
    fn drop(&mut self) {
        self._listeners.clear();
        self.state.is_live.set(false);
        let _ = self.state.animator.destroy();
        self.state.card.remove();
        self.state.status.remove();
    }
}

impl State {
    fn discard(state: &Rc<Self>, release: Release) {
        if state.is_discarding.replace(true) {
            return;
        }
        state.drag.borrow_mut().take();
        let target = match release {
            Release::Button => AnimatorValues {
                x: Some(400.0),
                opacity: Some(0.0),
                ..AnimatorValues::default()
            },
            Release::Throw { x, y } => {
                let speed = x.hypot(y);
                let boost = if speed < MIN_THROW {
                    MIN_THROW / speed.max(1.0)
                } else {
                    1.0
                };
                drop(state.animator.decay(AnimatorValues {
                    x: Some(if speed < 1.0 { MIN_THROW } else { x * boost }),
                    y: Some(y * boost),
                    ..AnimatorValues::default()
                }));
                AnimatorValues {
                    opacity: Some(0.0),
                    ..AnimatorValues::default()
                }
            }
        };
        let leaving = state.animator.animate(target, AnimatorOptions::default());
        let state = state.clone();
        spawn_local(async move {
            if leaving.await.is_ok() && state.is_live.get() {
                state.deal().await;
            } else {
                state.is_discarding.set(false);
            }
        });
    }

    async fn deal(&self) {
        let previous = self.top.get();
        let top = (previous + 1) % DECK.len();
        self.status
            .set_text_content(Some(&format!("{} discarded", DECK[previous].1)));
        self.top.set(top);
        self.card.set_text_content(Some(DECK[top].0));
        let _ = self.card.set_attribute("aria-label", DECK[top].1);
        let _ = self.animator.set(AnimatorValues {
            x: Some(0.0),
            y: Some(0.0),
            scale: Some(0.9),
            rotate: Some(0.0),
            opacity: Some(0.0),
        });
        self.is_discarding.set(false);
        let _ = self
            .animator
            .animate(
                AnimatorValues {
                    scale: Some(1.0),
                    opacity: Some(1.0),
                    ..AnimatorValues::default()
                },
                AnimatorOptions::default(),
            )
            .await;
    }

    fn down(state: &Rc<Self>, event: PointerEvent) {
        if state.is_discarding.get() || state.card.set_pointer_capture(event.pointer_id()).is_err()
        {
            return;
        }
        let Ok(pos) = state.animator.get() else {
            return;
        };
        let _ = state.animator.set(position(pos.x, pos.y, pos.rotate));
        *state.drag.borrow_mut() = Some(Drag {
            pointer: event.pointer_id(),
            origin: (
                f64::from(event.client_x()) - pos.x,
                f64::from(event.client_y()) - pos.y,
            ),
            samples: Vec::new(),
        });
    }

    fn moved(state: &Rc<Self>, event: PointerEvent) {
        let mut current = state.drag.borrow_mut();
        let Some(drag) = current
            .as_mut()
            .filter(|drag| drag.pointer == event.pointer_id())
        else {
            return;
        };
        let x = f64::from(event.client_x()) - drag.origin.0;
        let y = f64::from(event.client_y()) - drag.origin.1;
        let t = event.time_stamp();
        drag.samples.retain(|(sampled, ..)| t - sampled <= 80.0);
        drag.samples.push((t, x, y));
        let _ = state.animator.set(position(x, y, x / 18.0));
    }

    fn take_drag(&self, event: &PointerEvent) -> Option<Drag> {
        let mut drag = self.drag.borrow_mut();
        if drag
            .as_ref()
            .is_some_and(|drag| drag.pointer == event.pointer_id())
        {
            drag.take()
        } else {
            None
        }
    }

    fn cancel(state: &Rc<Self>, event: PointerEvent) {
        if state.take_drag(&event).is_some() {
            drop(
                state
                    .animator
                    .animate(position(0.0, 0.0, 0.0), AnimatorOptions::default()),
            );
        }
    }

    fn up(state: &Rc<Self>, event: PointerEvent) {
        let Some(drag) = state.take_drag(&event) else {
            return;
        };
        let mut recent = drag
            .samples
            .iter()
            .filter(|(t, ..)| event.time_stamp() - t <= 80.0);
        let first = recent.next();
        let (vx, vy) = match (first, recent.next_back()) {
            (Some(&(start, x, y)), Some(&(end, to_x, to_y))) if end > start => {
                let seconds = (end - start) / 1000.0;
                ((to_x - x) / seconds, (to_y - y) / seconds)
            }
            _ => (0.0, 0.0),
        };
        if vx.abs() > THROW_SPEED {
            Self::discard(state, Release::Throw { x: vx, y: vy });
        } else {
            drop(state.animator.animate(
                position(0.0, 0.0, 0.0),
                AnimatorOptions {
                    velocity: AnimatorValues {
                        x: Some(vx),
                        y: Some(vy),
                        ..AnimatorValues::default()
                    },
                },
            ));
        }
    }
}

fn position(x: f64, y: f64, rotate: f64) -> AnimatorValues {
    AnimatorValues {
        x: Some(x),
        y: Some(y),
        rotate: Some(rotate),
        ..AnimatorValues::default()
    }
}

pub(crate) fn animator_error(error: impl std::fmt::Display) -> JsValue {
    JsValue::from_str(&error.to_string())
}
