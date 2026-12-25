//! Meta Astryx `utils/coarsePointer.ts`, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`.

use web_sys::Window;

use super::touch_queries::TOUCH_QUERY;

/// Read the current primary pointer query in the supplied document view.
/// Missing views or unavailable media queries do not match.
pub(crate) fn is_coarse_pointer(view: Option<&Window>) -> bool {
    view.and_then(|view| view.match_media(TOUCH_QUERY).ok().flatten())
        .is_some_and(|query| query.matches())
}
