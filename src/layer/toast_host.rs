// Adapted from Astryx Layer/toastHost.tsx. See THIRD_PARTY_NOTICES.md.
use std::collections::HashSet;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;

use super::layer_provider::LayerToastConfig;
use crate::toast::ToastEntry;
use crate::{
    ToastCollisionBehavior, ToastDismissFn, ToastDismissReason, ToastOptions, ToastViewport,
};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct ToastQueue {
    entries: Signal<Vec<ToastEntry>>,
    mounted_rows: CopyValue<HashSet<u64>>,
}

impl ToastQueue {
    pub(crate) fn provide() -> Self {
        use_context_provider(|| Self {
            entries: Signal::new(Vec::new()),
            mounted_rows: CopyValue::new(HashSet::new()),
        })
    }

    pub(crate) fn show(mut self, options: ToastOptions) -> ToastDismissFn {
        let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut entries) = self.entries.try_write() {
            let namesake = options
                .unique_id
                .as_ref()
                .filter(|id| !id.is_empty())
                .and_then(|id| {
                    entries
                        .iter()
                        .position(|e| e.options.unique_id.as_ref() == Some(id))
                });
            let mut entry = ToastEntry {
                id,
                row_key: id,
                options,
                is_exiting: false,
            };
            match namesake {
                None => entries.push(entry),
                Some(index)
                    if entry.options.collision_behavior == ToastCollisionBehavior::Overwrite =>
                {
                    if !entries[index].is_exiting {
                        entry.row_key = entries[index].row_key;
                    }
                    entries[index] = entry;
                }
                Some(_) => {}
            }
        }
        Rc::new(move || self.dismiss(id, ToastDismissReason::Manual))
    }

    pub(crate) fn dismiss(mut self, id: u64, reason: ToastDismissReason) {
        let Ok(mut entries) = self.entries.try_write() else {
            return;
        };
        let Some(index) = entries.iter().position(|e| e.id == id && !e.is_exiting) else {
            return;
        };
        let entry = &mut entries[index];
        let on_hide = entry.options.on_hide.clone();
        if self.mounted_rows.peek().contains(&entry.row_key) {
            entry.is_exiting = true;
        } else {
            entries.remove(index);
        }
        // Callers can use the same queue synchronously from on_hide.
        drop(entries);
        if let Some(on_hide) = on_hide {
            on_hide(reason);
        }
    }

    pub(crate) fn visible(self, max_visible: usize) -> Vec<ToastEntry> {
        let entries = self.entries.read();
        let start = if max_visible == 0 {
            0
        } else {
            entries.len().saturating_sub(max_visible)
        };
        entries[start..].to_vec()
    }

    pub(crate) fn mounted(mut self, row_key: u64) {
        self.mounted_rows.write().insert(row_key);
    }

    pub(crate) fn unmounted(mut self, row_key: u64) {
        if let Ok(mut mounted) = self.mounted_rows.try_write() {
            mounted.remove(&row_key);
        }
        // A leaving row pushed beyond the visible limit cannot finish an exit.
        if let Ok(mut entries) = self.entries.try_write() {
            entries.retain(|e| e.row_key != row_key || !e.is_exiting);
        }
    }

    #[cfg(target_arch = "wasm32")]
    pub(crate) fn finish(mut self, id: u64) {
        if let Ok(mut entries) = self.entries.try_write() {
            entries.retain(|e| e.id != id || !e.is_exiting);
        }
    }
}

#[component]
pub(crate) fn ToastHostOutlet(children: Element, toast: LayerToastConfig) -> Element {
    rsx! {
        ToastViewport { position: toast.position, max_visible: toast.max_visible, inset: toast.inset,
            {children}
        }
    }
}
