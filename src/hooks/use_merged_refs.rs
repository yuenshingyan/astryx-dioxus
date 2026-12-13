use std::cell::RefCell;
use std::rc::Rc;

use dioxus::core::queue_effect;
use dioxus::prelude::*;

use crate::utils::merge_refs::publish_refs;
pub use crate::utils::merge_refs::{MergedRef, MountedRef, MountedRefCallback};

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

fn attach(state: &RefCell<State>, refs: Rc<RefSlots>, element: Rc<MountedData>) {
    let previous = state.borrow_mut().attachment.replace(Attachment {
        refs: refs.clone(),
        element: element.clone(),
    });
    if let Some(previous) = previous {
        publish_refs(previous.refs.as_ref(), None);
    }
    publish_refs(refs.as_ref(), Some(&element));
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
            publish_refs(previous.refs.as_ref(), None);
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
