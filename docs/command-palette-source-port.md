# Source-backed CommandPalette prerequisite

Reference: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`CommandPalette/{CommandPalette,CommandPaletteContext,CommandPaletteInput,CommandPaletteItem}.tsx`
(context is `.ts`), `Typeahead/createStaticSource.ts` and
`hooks/useAnnounceRenderedText.ts`. Original bytes/Git blobs are verified in
`.git/astryx-evidence/command-palette-group-04696367/parent-pinned-sources.json`
and `.git/astryx-evidence/palette-parent-4bf65bde/`.

## Additive API, current owners

`CommandPaletteWithOptions` accepts the existing `TypeaheadSearchSource`. The
flat `CommandPalette`, `CommandPaletteOption`, current props and source enum
remain unchanged. Sources, search/cancellation and pure static construction stay
with Typeahead; grouping, the list interaction bridge and presentation stay with
CommandPalette. Only crate visibility/re-exports expose the existing request
engine. No dependency, extra provider/context, transport or ownership move.
The saved parent `0109c0f5` was recovery material, not a wholesale restoration.

A missing `value` is a launcher. A supplied value is a controlled picker; a
callback reports activation but does not commit the value. Selection and
highlight remain independent. Empty-string headings are groups, repeated headings
merge in first-seen order, and ungrouped entries follow all groups. IDs are
first-match deduplicated consistently with the existing search engine.

The current input context, retained list surface, Dialog dimensions and default
or caller-supplied input/footer/empty content remain in use. A renderer receives
the source item and persistent selection, without replacing option semantics.
Labels and result-count formatting can be supplied by the application.

## Requests and interactions

The shared engine cancels obsolete tasks and rejects old partial-result contexts.
Committed results provide immediate label-only optimistic narrowing while a new
custom query is pending; current partial answers can replace that view. A settled
empty query can retain its empty content during the next pending query, without
announcing it as a new result before settlement. Close resets the query and
snapshot even if the caller declines the close request. Reopen bootstraps; source
replacement while open reruns the shown query. Actual owner removal cancels tasks
and disposes the list listener/controller.

The delegated hover listener uses an O(1) current value lookup. Pointer highlight
does not scroll. Keyboard navigation skips disabled entries, follows grouped DOM
order, wraps arrows, uses PageUp/PageDown for boundaries, leaves Home/End to the
editable field and always prevents Enter submission. Live highlight reads avoid
using an earlier frame's position for consecutive keys. Inline Escape requests
close; modal Escape remains delegated to the existing Dialog stack. Keyboard
scroll is limited to the result viewport, an explicit Rust adapter boundary rather
than verified equivalence to every upstream ancestor-scroll case.

## Announcements and limits

Settled nonempty queries announce a count (English fallback, or a caller formatter).
Bootstrap clears old status. Settled empty content uses the existing rendered-text
hook, with its newly source-backed optional **occasion**. A later query can speak
unchanged words again; old callers retain appearance/text deduplication. The JS
receiver still accepts its original four-field configuration; the additive fifth
field defaults to an empty occasion. This does not alter a public serialized API.

This is a bounded parent prerequisite, **not full CommandPalette or Group acceptance**.
Exact upstream delayed Loading/busy-start-settle coordination, ICU defaults,
generic JavaScript object/source error/cancel interfaces, full composed context
inheritance, modal-specific interaction parity, independent React paint, physical
input, speech and hydration remain open. The busy spinner and pending/settled
DOM/live-region transitions are not evidence of spoken screen-reader output.
No canonical requirements, full parents, inventory, historical outcomes or queue
holds advance. The current Group follow-up restores Basic's exact source Toast
messages using the existing public host, while retaining labeled diagnostic output;
it was verified published in #517 with all 15 checks and 20 browser suites (see the Group port notes). The
six-entry data-driven recipe sits beside the existing composed example, but full
Group migration remains open.

## Preserved development evidence

- Initial mount binding targeted Empty's unsupported `onmounted` prop; attach the
  existing selector-based hook through the retained ListSurface, as the flat parent does.
- Fixture callback needed an explicit bool type and pending Eval mutable access.
- Inline Dialog closes by retaining a hidden root, not removing it. The harness
  now asserts that existing contract; only actual owner disposal asserts removal.
- A Copy Eval field escaped its fixture Drop guard. An owned async receiver now
  keeps the complete guard in the pending future, including before its first poll.
- A pointer left above the scrolling list generated a genuine hover between two
  keyboard events. The retained trace proves that input interleaving. Keyboard
  scenarios now park the pointer outside after the separate trusted-hover test;
  no hover behavior, cases, expectations, comparator or budget was weakened.
- The empty-Enter observer originally ran at the input before delegated handling.
  Observing at the window bubble boundary measures completed default prevention.
- Review found stale bootstrap count status and missing per-query empty occasions.
  Both were repaired with explicit regressions, alongside pending same-owner
  close/reopen, delayed bootstrap, retained old contexts and listener removal.

Original logs remain under `.git/astryx-evidence/palette-parent-4bf65bde/`.
No automatic retry, suppression, dependency change or budget increase was used.
