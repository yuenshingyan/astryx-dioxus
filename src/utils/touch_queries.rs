//! Meta Astryx `utils/touchQueries.ts`, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
//! See `THIRD_PARTY_NOTICES.md`.

/// Matches the primary pointer, independently of other available pointers or hover.
/// Callers that observe changes own the media query in their element's document view.
pub(crate) const TOUCH_QUERY: &str = "(pointer: coarse)";
