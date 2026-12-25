use std::cell::{Cell, RefCell};
use std::rc::Rc;

use dioxus::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::js_sys::WeakMap;
use web_sys::{Document, Element, Window, window};

use super::batch::{Words, join_repeat, joined};
use super::routing::{
    Delivery, Destination, ExplicitAnchor, Observation, observer_options, transient_destination,
};
use super::{AnnouncePoliteness, UseAnnounceOptions};

const CLEAR_AFTER_MS: i32 = 2000;
const HIDDEN_STYLE: &str = concat!(
    "position:absolute;width:1px;height:1px;margin:-1px;padding:0;",
    "overflow:hidden;clip:rect(0,0,0,0);white-space:nowrap;border:0;",
    "inset-block-start:0;inset-inline-start:0;pointer-events:none;user-select:none;"
);

thread_local! {
    static RUNTIME: RefCell<Runtime> = RefCell::new(Runtime::default());
}

pub(super) fn use_explicit_announcer(
    anchor_id: &str,
    options: UseAnnounceOptions,
) -> EventHandler<(String, AnnouncePoliteness)> {
    let instance = use_hook(|| Rc::new(RefCell::new(None::<Announcer>)));
    let effect_instance = instance.clone();
    let anchor_id = anchor_id.to_owned();
    use_effect(use_reactive!(|anchor_id| {
        effect_instance.borrow_mut().take();
        let Some(anchor) = window()
            .and_then(|window| window.document())
            .and_then(|document| document.get_element_by_id(&anchor_id))
        else {
            return;
        };
        let announcer = Announcer::with_anchor(Some(ExplicitAnchor::new(anchor.clone())));
        for politeness in [AnnouncePoliteness::Polite, AnnouncePoliteness::Assertive] {
            announcer.prepare(&anchor, politeness);
        }
        effect_instance.replace(Some(announcer));
    }));
    let cleanup = instance.clone();
    use_drop(move || {
        cleanup.borrow_mut().take();
    });
    use_callback(move |(text, politeness)| {
        if let Some(announcer) = instance.borrow().as_ref() {
            announcer.send(text, politeness, options.has_replace);
        }
    })
}

/// Owns the queued shares of one transient browser writer. Dropping the writer
/// withdraws its unexposed shares without taking back other writers' words.
pub(crate) struct Announcer {
    owner: u64,
    previous: Cell<Option<u64>>,
    anchor: Option<ExplicitAnchor>,
}

impl Announcer {
    pub(crate) fn new() -> Self {
        Self::with_anchor(None)
    }

    fn with_anchor(anchor: Option<ExplicitAnchor>) -> Self {
        let owner = RUNTIME.with(|runtime| runtime.borrow_mut().next_id());
        Self {
            owner,
            previous: Cell::new(None),
            anchor,
        }
    }

    /// Mount the persistent empty channel before its first outcome.
    pub(crate) fn prepare(&self, element: &Element, politeness: AnnouncePoliteness) {
        let destination = match &self.anchor {
            Some(anchor) => anchor.delivery().resolve(element),
            None => transient_destination(element),
        };
        if let Some(Destination::Channel(container)) = destination {
            let _ = RUNTIME.with(|runtime| runtime.borrow().target(&container, politeness));
        }
    }

    fn send(&self, text: String, politeness: AnnouncePoliteness, has_replace: bool) {
        if let Some(anchor) = &self.anchor {
            self.submit(
                &anchor.element,
                text,
                politeness,
                Source::Explicit(anchor.delivery()),
                has_replace,
            );
        }
    }

    /// Queue rendered/transient words that must still be eligible before writing.
    /// The eligibility check is a read-only DOM/state check, not another writer.
    pub(crate) fn announce(
        &self,
        element: &Element,
        text: String,
        politeness: AnnouncePoliteness,
        is_eligible: impl Fn() -> bool + 'static,
    ) {
        self.submit(
            element,
            text,
            politeness,
            Source::Transient(Box::new(is_eligible)),
            false,
        );
    }

    /// Withdraw this writer's shares without clearing already exposed text.
    pub(crate) fn withdraw_pending(&self) {
        RUNTIME.with(|runtime| {
            runtime
                .borrow_mut()
                .withdraw(|share| share.owner == self.owner)
        });
    }

    fn submit(
        &self,
        element: &Element,
        text: String,
        politeness: AnnouncePoliteness,
        mut source: Source,
        has_replace: bool,
    ) {
        if !source.is_eligible() {
            return;
        }
        RUNTIME.with(|runtime| {
            let mut runtime = runtime.borrow_mut();
            if let Some(previous) = self.previous.take().filter(|_| has_replace) {
                runtime.withdraw(|share| share.id == previous);
            }
            if text.is_empty() {
                if let Source::Explicit(delivery) = &mut source {
                    runtime.clear(element, delivery, politeness);
                }
                return;
            }
            let id = runtime.next_id();
            let mut share = Share {
                id,
                owner: self.owner,
                element: element.clone(),
                politeness,
                words: Words { text, order: id },
                source,
                is_exposed: false,
            };
            if let Some(destination) = share.destination() {
                if has_replace {
                    self.previous.set(Some(id));
                }
                runtime.enqueue(share, destination);
            }
        });
    }
}

impl Drop for Announcer {
    fn drop(&mut self) {
        // A dialog dismissal can remove the caller before its outcome reaches
        // the revealed channel. Only those explicit receipts may outlive it.
        let _ = RUNTIME.try_with(|runtime| {
            runtime
                .borrow_mut()
                .withdraw(|share| share.owner == self.owner && share.source.origin().is_none());
        });
    }
}

enum Source {
    Explicit(Delivery),
    Transient(Box<dyn Fn() -> bool>),
}

impl Source {
    fn is_eligible(&self) -> bool {
        match self {
            Self::Explicit(_) => true,
            Self::Transient(is_eligible) => is_eligible(),
        }
    }

    fn is_explicit(&self) -> bool {
        matches!(self, Self::Explicit(_))
    }

    fn origin(&self) -> Option<&Element> {
        match self {
            Self::Explicit(delivery) => delivery.origin.as_ref(),
            Self::Transient(_) => None,
        }
    }
}

struct Share {
    id: u64,
    owner: u64,
    element: Element,
    politeness: AnnouncePoliteness,
    words: Words,
    source: Source,
    is_exposed: bool,
}

impl Share {
    fn destination(&mut self) -> Option<Destination> {
        match &mut self.source {
            Source::Explicit(delivery) => delivery.resolve(&self.element),
            Source::Transient(is_eligible) if is_eligible() => transient_destination(&self.element),
            Source::Transient(_) => None,
        }
    }
}

#[derive(Default)]
struct Runtime {
    sequence: u64,
    polite_targets: WeakMap,
    assertive_targets: WeakMap,
    channels: Vec<Channel>,
    held: Vec<Share>,
    hold_watch: Option<HoldWatch>,
}

impl Runtime {
    fn next_id(&mut self) -> u64 {
        self.sequence += 1;
        self.sequence
    }

    fn target(&self, container: &Element, politeness: AnnouncePoliteness) -> Option<Element> {
        let targets = match politeness {
            AnnouncePoliteness::Polite => &self.polite_targets,
            AnnouncePoliteness::Assertive => &self.assertive_targets,
        };
        if let Ok(target) = targets.get(container.unchecked_ref()).dyn_into::<Element>() {
            if !target.is_connected() {
                container.append_child(&target).ok()?;
            }
            return Some(target);
        }
        let document = container.owner_document()?;
        let target = document.create_element("div").ok()?;
        let data_attr = if is_body(container) {
            "data-astryx-live-region"
        } else {
            "data-astryx-modal-live-region"
        };
        let role = match politeness {
            AnnouncePoliteness::Polite => "status",
            AnnouncePoliteness::Assertive => "alert",
        };
        for (name, value) in [
            (data_attr, politeness.as_str()),
            ("role", role),
            ("aria-live", politeness.as_str()),
            ("aria-atomic", "true"),
            ("style", HIDDEN_STYLE),
        ] {
            target.set_attribute(name, value).ok()?;
        }
        container.append_child(&target).ok()?;
        targets.set(container.unchecked_ref(), target.as_ref());
        Some(target)
    }

    fn enqueue(&mut self, mut share: Share, destination: Destination) {
        let Destination::Channel(container) = destination else {
            let origin = share.source.origin();
            let politeness = share.politeness;
            let repeats = self
                .held
                .iter_mut()
                .filter(|other| other.politeness == politeness && other.source.origin() == origin);
            join_repeat(&mut share.words, repeats.map(|other| &mut other.words));
            if self.hold_watch.is_none() {
                self.hold_watch = share.element.owner_document().and_then(HoldWatch::new);
            }
            if self.hold_watch.is_some() {
                self.held.push(share);
            }
            return;
        };
        let Some(target) = self.target(&container, share.politeness) else {
            return;
        };
        let mut channel = self
            .take_channel(|channel| {
                channel.container == container && channel.politeness == share.politeness
            })
            .unwrap_or_else(|| Channel {
                id: self.next_id(),
                container,
                target,
                politeness: share.politeness,
                shares: Vec::new(),
                write: None,
                settle: None,
                expiry: None,
            });
        join_repeat(
            &mut share.words,
            channel.shares.iter_mut().map(|other| &mut other.words),
        );
        channel.shares.push(share);
        if channel.write.is_none() {
            channel.settle = None;
            channel.expiry = None;
            channel.shares.retain(|share| !share.is_exposed);
            channel.clear_text();
            let id = channel.id;
            channel.write = Deferred::new(Delay::Frame, move || {
                RUNTIME.with(|runtime| runtime.borrow_mut().write(id));
            });
        }
        if channel.write.is_some() {
            self.channels.push(channel);
        }
    }

    fn take_channel(&mut self, predicate: impl FnMut(&Channel) -> bool) -> Option<Channel> {
        let index = self.channels.iter().position(predicate)?;
        Some(self.channels.remove(index))
    }

    fn withdraw(&mut self, mut should_withdraw: impl FnMut(&Share) -> bool) {
        self.held.retain(|share| !should_withdraw(share));
        self.stop_watching_if_idle();
        self.channels.retain_mut(|channel| {
            let count = channel.shares.len();
            channel
                .shares
                .retain(|share| share.is_exposed || !should_withdraw(share));
            if channel.shares.len() == count {
                return true;
            }
            if channel.shares.is_empty() {
                channel.clear_text();
                return false;
            }
            if channel.write.is_none() {
                channel.update_text();
            }
            true
        });
    }

    fn clear(
        &mut self,
        element: &Element,
        delivery: &mut Delivery,
        politeness: AnnouncePoliteness,
    ) {
        let origin = delivery.origin.clone();
        if let Some(container) = delivery.clear_channel(element)
            && let Some(channel) = self.take_channel(|channel| {
                channel.container == container && channel.politeness == politeness
            })
        {
            channel.clear_text();
        }
        self.held.retain(|share| {
            share.politeness != politeness || share.source.origin() != origin.as_ref()
        });
        self.stop_watching_if_idle();
    }

    fn stop_watching_if_idle(&mut self) {
        if self.held.is_empty() {
            self.hold_watch = None;
        }
    }

    fn flush_held(&mut self) {
        for mut share in std::mem::take(&mut self.held) {
            match share.destination() {
                Some(Destination::Held) => self.held.push(share),
                Some(destination) => self.enqueue(share, destination),
                None => {}
            }
        }
        self.stop_watching_if_idle();
    }

    fn recheck(&mut self, channel: &mut Channel, is_settle: bool) {
        for mut share in std::mem::take(&mut channel.shares) {
            if is_settle && (!share.source.is_explicit() || share.is_exposed) {
                channel.shares.push(share);
                continue;
            }
            match share.destination() {
                Some(Destination::Channel(container)) if container == channel.container => {
                    channel.shares.push(share);
                }
                Some(destination) if share.source.is_explicit() => self.enqueue(share, destination),
                _ => {}
            }
        }
    }

    fn write(&mut self, id: u64) {
        let Some(mut channel) = self.take_channel(|channel| channel.id == id) else {
            return;
        };
        channel.write = None;
        self.recheck(&mut channel, false);
        if channel.shares.is_empty() {
            return;
        }
        channel.update_text();
        // Explicit page outcomes are exposed at the write. Modal outcomes
        // remain withdrawable for one more frame so they can cross dismissal.
        if is_body(&channel.container) {
            for share in &mut channel.shares {
                share.is_exposed = share.source.is_explicit();
            }
        }
        channel.settle = Deferred::new(Delay::Frame, move || {
            RUNTIME.with(|runtime| runtime.borrow_mut().settle(id));
        });
        channel.expiry = Deferred::new(Delay::ClearText, move || {
            RUNTIME.with(|runtime| runtime.borrow_mut().expire(id));
        });
        if channel.expiry.is_some() {
            self.channels.push(channel);
        } else {
            channel.clear_text();
        }
    }

    fn settle(&mut self, id: u64) {
        let Some(mut channel) = self.take_channel(|channel| channel.id == id) else {
            return;
        };
        channel.settle = None;
        let count = channel.shares.len();
        self.recheck(&mut channel, true);
        if channel.shares.is_empty() {
            channel.clear_text();
        } else {
            if channel.shares.len() != count {
                channel.update_text();
            }
            channel.shares.clear();
            if channel.expiry.is_some() {
                self.channels.push(channel);
            } else {
                channel.clear_text();
            }
        }
    }

    fn expire(&mut self, id: u64) {
        if let Some(mut channel) = self.take_channel(|channel| channel.id == id) {
            channel.expiry = None;
            channel.clear_text();
            // A throttled animation frame can settle after its text has
            // expired; keep its dismissal routing alive until it runs.
            if channel.settle.is_some() {
                self.channels.push(channel);
            }
        }
    }
}

fn is_body(container: &Element) -> bool {
    container
        .owner_document()
        .and_then(|document| document.body())
        .as_ref()
        .is_some_and(|body| &**body == container)
}

struct Channel {
    id: u64,
    container: Element,
    target: Element,
    politeness: AnnouncePoliteness,
    shares: Vec<Share>,
    write: Option<Deferred>,
    settle: Option<Deferred>,
    expiry: Option<Deferred>,
}

impl Channel {
    fn update_text(&self) {
        let text = joined(self.shares.iter().map(|share| &share.words));
        if self.target.text_content().as_deref() != Some(&text) {
            self.target.set_text_content(Some(&text));
        }
    }

    fn clear_text(&self) {
        self.target.set_text_content(Some(""));
    }
}

#[derive(Clone, Copy)]
enum Delay {
    Frame,
    ClearText,
}

struct Deferred {
    window: Window,
    id: i32,
    delay: Delay,
    _callback: Closure<dyn Fn()>,
}

impl Deferred {
    fn new(delay: Delay, action: impl Fn() + 'static) -> Option<Self> {
        let window = window()?;
        let callback = Closure::own_aborting(action);
        let function = callback.as_js_value().unchecked_ref();
        let id = match delay {
            Delay::Frame => window.request_animation_frame(function),
            Delay::ClearText => window
                .set_timeout_with_callback_and_timeout_and_arguments_0(function, CLEAR_AFTER_MS),
        }
        .ok()?;
        Some(Self {
            window,
            id,
            delay,
            _callback: callback,
        })
    }
}

impl Drop for Deferred {
    fn drop(&mut self) {
        match self.delay {
            Delay::Frame => {
                let _ = self.window.cancel_animation_frame(self.id);
            }
            Delay::ClearText => self.window.clear_timeout_with_handle(self.id),
        }
    }
}

struct HoldWatch {
    document: Document,
    focus: Closure<dyn Fn()>,
    _observation: Observation,
}

impl HoldWatch {
    fn new(document: Document) -> Option<Self> {
        fn flush() {
            RUNTIME.with(|runtime| runtime.borrow_mut().flush_held());
        }
        let options = observer_options(
            &["open", "inert", "aria-hidden", "hidden", "data-open"],
            true,
        )?;
        let observer = Observation::new(flush)?;
        observer.observe(document.body()?.as_ref(), &options);
        let focus = Closure::own_aborting(flush);
        document
            .add_event_listener_with_callback("focusin", focus.as_js_value().unchecked_ref())
            .ok()?;
        Some(Self {
            document,
            focus,
            _observation: observer,
        })
    }
}

impl Drop for HoldWatch {
    fn drop(&mut self) {
        let _ = self.document.remove_event_listener_with_callback(
            "focusin",
            self.focus.as_js_value().unchecked_ref(),
        );
    }
}
