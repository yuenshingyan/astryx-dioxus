// Adapted from Astryx useAnnounce. See THIRD_PARTY_NOTICES.md.

use dioxus::prelude::*;

// ModalAnnounceProvider's presentation/exit routing is not a migrated surface.
pub(crate) const ANNOUNCE_CONTROLLER: &str = include_str!("use_announce.js");

/// Returns a callback for announcing explicit transitions politely on the web.
///
/// `anchor_id` must identify a stable element rendered by the caller. It locates
/// the live region in the page or the enclosing native modal. Call the callback
/// from the handler that produced the outcome, not from rendering; do not also
/// expose the same outcome through an alert or another live region.
pub fn use_announce(anchor_id: &str) -> EventHandler<String> {
    let mut controller = use_signal(|| None::<document::Eval>);
    let anchor_id = anchor_id.to_owned();
    use_effect(use_reactive!(|anchor_id| {
        if let Some(previous) = controller.write().take() {
            let _ = previous.send(false);
        }
        let eval = document::eval(&format!(
            "{ANNOUNCE_CONTROLLER}\n{}",
            include_str!("announce_transition.js")
        ));
        let _ = eval.send(anchor_id);
        controller.set(Some(eval));
    }));
    use_drop(move || {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(false);
        }
    });
    use_callback(move |message: String| {
        if let Some(eval) = *controller.peek() {
            let _ = eval.send(message);
        }
    })
}
