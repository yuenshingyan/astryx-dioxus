// Adapted from Astryx useAnnounce. See THIRD_PARTY_NOTICES.md.

use dioxus::prelude::*;

#[cfg(any(target_arch = "wasm32", test))]
mod batch;
#[cfg(target_arch = "wasm32")]
mod browser;
#[cfg(target_arch = "wasm32")]
mod routing;

#[cfg(target_arch = "wasm32")]
pub(crate) use browser::Announcer;
#[cfg(target_arch = "wasm32")]
use browser::use_explicit_announcer;
#[cfg(target_arch = "wasm32")]
pub(crate) use routing::unique_match;

/// Urgency of a screen reader announcement.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AnnouncePoliteness {
    /// Wait until the screen reader is idle. Use for counts and confirmations.
    #[default]
    Polite,
    /// Interrupt the current speech. Reserve for urgent errors and alerts.
    Assertive,
}

#[cfg(target_arch = "wasm32")]
impl AnnouncePoliteness {
    fn as_str(self) -> &'static str {
        match self {
            Self::Polite => "polite",
            Self::Assertive => "assertive",
        }
    }
}

/// Settings for [`use_announce_with_options`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct UseAnnounceOptions {
    /// Replace this instance's previous pending message, even at a different
    /// urgency. Defaults to false (join). Use a separate instance for each
    /// independent changing status, such as result count and selection count.
    pub has_replace: bool,
}

/// An imperative announcement handle returned by [`use_announce_with_options`].
#[derive(Clone, Copy)]
pub struct UseAnnounce {
    send: EventHandler<(String, AnnouncePoliteness)>,
}

impl UseAnnounce {
    /// Announce a polite status. An empty message clears the polite channel.
    pub fn announce(self, message: impl Into<String>) {
        self.announce_with_politeness(message, AnnouncePoliteness::Polite);
    }

    /// Announce at the requested urgency, or clear that channel with an empty message.
    pub fn announce_with_politeness(
        self,
        message: impl Into<String>,
        politeness: AnnouncePoliteness,
    ) {
        self.send.call((message.into(), politeness));
    }
}

/// Returns a callback for announcing explicit transitions politely on the web.
///
/// `anchor_id` must identify a stable element rendered by the caller. It locates
/// the live region in the page or the enclosing native modal. Call the callback
/// from the handler that produced the outcome, not from rendering; do not also
/// expose the same outcome through an alert or another live region.
pub fn use_announce(anchor_id: &str) -> EventHandler<String> {
    let announcer = use_announce_with_options(anchor_id, UseAnnounceOptions::default());
    use_callback(move |message: String| announcer.announce(message))
}

/// Announces explicit outcomes through a persistent live region on the web.
///
/// `anchor_id` identifies a stable element in the caller's page or native modal.
/// Call the handle from the transition that produced the outcome. Report
/// result counts, loading or saved confirmations, and validation summaries
/// only when they aren't already conveyed by accessible content.
pub fn use_announce_with_options(anchor_id: &str, options: UseAnnounceOptions) -> UseAnnounce {
    #[cfg(target_arch = "wasm32")]
    let send = use_explicit_announcer(anchor_id, options);
    #[cfg(not(target_arch = "wasm32"))]
    let send = {
        let _ = (anchor_id, options);
        use_callback(|_: (String, AnnouncePoliteness)| {})
    };
    UseAnnounce { send }
}
