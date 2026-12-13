use std::cell::RefCell;
use std::rc::Rc;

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

/// One input to the merged-ref hook. Use `None` for unused slots.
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

// Ref assignment belongs to the upstream utility owner; the hook owns identity
// and the Dioxus mount lifetime, not a second independent fan-out implementation.
pub(crate) fn publish_refs(refs: &[Option<MergedRef>], element: Option<&Rc<MountedData>>) {
    for target in refs.iter().flatten() {
        match target {
            MergedRef::Object(slot) => *slot.0.borrow_mut() = element.cloned(),
            MergedRef::Callback(callback) => callback(element.cloned()),
        }
    }
}
