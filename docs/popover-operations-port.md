# Layer Popover operation ledger prerequisite

This ports `Layer/popoverOperations.ts` and the weak-map/set constructors from
`utils/sharedRealm.ts` at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`.
It is a bounded original-owner prerequisite, not the context-layer renderer,
a public Rust Layer API or a keyboard-hint implementation. No canonical detail,
inventory, queue assignment/result, report/archive or dispatch hold changes.

## Ownership and behavior

`src/layer/popover_operations.js` owns the original per-document operation state:

- Count nested controller-owned native operations, releasing the count in
  `finally` even when the operation throws.
- Count an observed unrequested native hide once, separately from own operations.
  Finish on its `toggle` event or the next task; release the losing timer/listener
  exactly once. Removal cannot strand the ledger waiting for a missing toggle.
- Run an idle callback immediately. Otherwise wait for both operation kinds to
  end, then schedule the detached callback batch one microtask per callback.
  A new operation before batch replay postpones it. Callers must recheck their
  conditions when callbacks run; this is not a serial task queue that waits for
  one callback's newly started asynchronous work before the next callback.
- Keep documents isolated while separately evaluated helper copies in the same
  JS realm share the existing named/versioned slots.

The independent utils owner supplies `sharedWeakMap`/`sharedWeakSet` using the
pinned `sharedState` contract. Existing `astryx.dioxus.shared/` keys and all prior
exports remain; the checked generated module additionally exports these two
constructors. No alternate registry, slot version, shape-validation/fallback
policy or React Core interoperation is invented. This does not prove arbitrary
cross-window realms or separately compiled Rust copies interoperate.

Private ledger helper names are qualified to avoid collisions in the existing
scoped eval concatenation; its five operation entry points retain their source
names. The runtime generator still combines only independently owned sources.

## Existing compiled consumer

HoverCard's native `showPopover` and both hide paths (normal close and owner
disposal) run through `runPopoverOperation`. Its `beforetoggle` binding observes
a close while its logical `data-open` is still true, matching the pinned
useLayer logical-open distinction. A requested close has already set that
logical state false. Disposal aborts the component binding, but still counts its
native hide. The ledger's zero-task backstop belongs to the native operation's
lifetime, not to a component binding; it completes even when the element leaves.

**Reveal scheduling is unchanged.** HoverCard does not gain deferred retries,
new timeout/cancellation decisions, external-hide reconciliation, new visibility
notifications or a source-equivalent full useLayer controller. Deferred replay
is exercised as the original helper contract, not claimed as a compiled reveal
recovery algorithm. Popover/HoverCard anchor snapshot restore semantics also
remain untouched.

## Evidence and limitations

`tests/popover_operations.browser.mjs` distinguishes:

- 21 source-order/document/copy checks: immediate/nested calls, throws/finally,
  separate hide kinds, overlap, postponed replay, removal backstop and a second
  document.
- 10 controlled scheduler/resource checks on a blank-page helper only: exact
  timer/listener loser cleanup, late toggles/no negative drift, one batch and
  separate callback microtasks, preserved thrown error and surviving callback.
  The expected replay error is caught by this controlled harness; this is not
  an independently observed uncaught browser-error delivery claim.
- A real native auto-popover closes from trusted CDP Escape input and exposes
  the browser-hide window through its actual `beforetoggle` event.
- Actual compiled Dioxus HoverCard show/close and owner-disposal paths expose
  an active own-operation count during native events, then replay after it ends.
  An external native hide while logical state stays true is observed separately.
  The probe is a separately evaluated copy using actual shared realm slots.
- Generator regression executes actual module/eval weak-helper interoperability;
  prior helper/module consumers and original HoverCard suites remain selected.

Raw source probes, controlled scheduler tests and compiled path observations
are not interchangeable. Fake scheduler hooks run only synchronously on the
blank-page helper and are restored before native/compiled cases; no production
clock or browser process budget is altered. Synthetic `toggle` events do not
prove native input; the native close-watcher case is separate. The original
compiled HoverCard call sites fail the retained unchanged accounting/replay
regression before integration.

The [verification record](prerequisite-implementation/Layer-popover-operations-verification.json)
records pinned blobs, source fingerprints and executed checks before publication.
All existing assertion sets and 75-second process budgets are retained, with no
suppression, automatic retry or comparator/trace relaxation. Full context hosting,
caller replay cancellation, all-overlay migration, independent React paint,
hydration, device/speech and all eight `useKeyboardHint` details remain open.
