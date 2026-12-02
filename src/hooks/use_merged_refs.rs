use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::queue_effect;
use dioxus::prelude::*;

/// A stored element ref. Clones refer to the same slot, even when it is empty.
#[derive(Clone, Debug, Default)]
pub struct MountedRef(Rc<RefCell<Option<Rc<MountedData>>>>);

impl MountedRef {
    /// Get the element currently attached to this ref, if any.
    pub fn get(&self) -> Option<Rc<MountedData>> {
        self.0.borrow().clone()
    }
}

impl PartialEq for MountedRef {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// Receives the mounted element on attach and `None` on detach.
pub type MountedRefCallback = Rc<dyn Fn(Option<Rc<MountedData>>)>;

/// One input to [`use_merged_refs`]. Use `None` for unused slots.
#[derive(Clone)]
pub enum MergedRef {
    /// Store the mounted element for later use.
    Object(MountedRef),
    /// Call user code on attach and detach. Retain the same `Rc` across renders
    /// unless the ref should be detached and replaced.
    Callback(MountedRefCallback),
}

impl PartialEq for MergedRef {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Object(left), Self::Object(right)) => left == right,
            (Self::Callback(left), Self::Callback(right)) => Rc::ptr_eq(left, right),
            _ => false,
        }
    }
}

/// A merged mount callback. Use `Rc::ptr_eq` to compare callback identity.
pub type MergedRefsCallback = Rc<dyn Fn(MountedEvent)>;

type RefSlots = [Option<MergedRef>; 6];

struct Binding {
    refs: Rc<RefSlots>,
    callback: MergedRefsCallback,
}

struct Attachment {
    refs: Rc<RefSlots>,
    element: Rc<MountedData>,
}

#[derive(Default)]
struct State {
    binding: Option<Binding>,
    attachment: Option<Attachment>,
}

fn publish(refs: &RefSlots, element: Option<&Rc<MountedData>>) {
    for target in refs.iter().flatten() {
        match target {
            MergedRef::Object(slot) => *slot.0.borrow_mut() = element.cloned(),
            MergedRef::Callback(callback) => callback(element.cloned()),
        }
    }
}

fn attach(state: &RefCell<State>, refs: Rc<RefSlots>, element: Rc<MountedData>) {
    let previous = state.borrow_mut().attachment.replace(Attachment {
        refs: refs.clone(),
        element: element.clone(),
    });
    if let Some(previous) = previous {
        publish(&previous.refs, None);
    }
    publish(&refs, Some(&element));
}

fn refresh(state: &RefCell<State>) {
    let (refs, element) = {
        let state = state.borrow();
        let (Some(binding), Some(attached)) = (&state.binding, &state.attachment) else {
            return;
        };
        if Rc::ptr_eq(&binding.refs, &attached.refs) {
            return;
        }
        (binding.refs.clone(), attached.element.clone())
    };
    attach(state, refs, element);
}

/// Combine up to six object and callback refs onto a single element.
///
/// Bind the returned callback with `onmounted: move |event| merged(event)`.
/// Its identity changes only when an input slot changes. A change detaches the
/// previous refs and attaches the new refs to the existing element after render.
/// No refs are populated during SSR.
///
/// Call this hook in the component that owns the element for its entire mounted
/// lifetime. For a conditional or keyed target, put the hook and element in the
/// same conditional or keyed child component so dropping it clears the refs.
/// Use the hook rather than allocating a new merged callback in RSX each render.
pub fn use_merged_refs(refs: [Option<MergedRef>; 6]) -> MergedRefsCallback {
    let state = use_hook(|| Rc::new(RefCell::new(State::default())));
    let cleanup_state = state.clone();
    use_drop(move || {
        let previous = cleanup_state.borrow_mut().attachment.take();
        if let Some(previous) = previous {
            publish(&previous.refs, None);
        }
    });

    if let Some(binding) = &state.borrow().binding
        && *binding.refs == refs
    {
        return binding.callback.clone();
    }

    let refs = Rc::new(refs);
    let weak_state = Rc::downgrade(&state);
    let mount_refs = refs.clone();
    let callback: MergedRefsCallback = Rc::new(move |event| {
        let Some(state) = weak_state.upgrade() else {
            return;
        };
        let is_current = state
            .borrow()
            .binding
            .as_ref()
            .is_some_and(|binding| Rc::ptr_eq(&binding.refs, &mount_refs));
        if is_current {
            attach(&state, mount_refs.clone(), event.data());
        }
    });
    state.borrow_mut().binding = Some(Binding {
        refs,
        callback: callback.clone(),
    });

    // Dioxus only sends onmounted for a DOM mount, not when a handler changes.
    // Read the latest binding at commit time in case several renders queued a refresh.
    queue_effect(move || refresh(&state));
    callback
}
