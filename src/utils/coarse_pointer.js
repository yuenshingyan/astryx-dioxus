// Meta Astryx utils/coarsePointer.ts, pin 476a3153417dbf75c565f7df05b0784e94ddd59e.
// See THIRD_PARTY_NOTICES.md. Requires the existing touch_queries.js owner.
function isCoarsePointer(view) {
  return typeof view?.matchMedia === 'function' && view.matchMedia(TOUCH_QUERY).matches;
}
