# Shared Layer dismissal: historical blocked draft

Historical status at `f1485505f3de80f4917572fe9b33b2ecae7e3da5`, not the current
implementation state. The user subsequently approved the explicit ordering rule.
See the [current bounded prerequisite](shared-layer-dismissal-port.md) for the
correction, retained/strengthened regression and remaining publication gates.
The failed evidence below is preserved rather than reclassified as passing.

**Not accepted or authorized to merge.** The next shared Layer/FocusTrap/Dialog
scope was approved by continuation after the explicit scope request in #520.
This draft implements that bounded prerequisite, not the context-layer renderer,
public `useLayerDismissal` Rust API, anchored hint, or `useKeyboardHint`.
No checkbox, integration count, queue assignment/result or hold changes.

## Implemented candidate

- Layer-owned stack, private registration lifecycle and independent logical
  depth provider. The upstream stack/IME JavaScript is type-erased from the
  pinned source at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
- Existing FocusTrap joins the shared stack but retains its public focus-inside
  Escape contract via a presence predicate. This compatibility adapter is not a
  claim of complete upstream FocusTrap equivalence. Tab/focus restoration and
  every preexisting browser assertion remain intact.
- Dialog owns native `cancel` and uses shared ranking for Escape. Inline mode
  opts out. Required dialogs use `block`; native-boundary prevention runs through
  the same dispatcher only when the required Dialog is topmost, so a child can
  own the first press. Existing required-dialog prevention assertions are retained.
- Callback refresh, refused controlled closes, document rekey, stable identity
  during active changes, new identity on reopen and listener cleanup.
- `LayerDepthProvider` is additive, DOM-free, and independent of content/scoped,
  theme, inset and toast contexts. No existing prop shape changes.

The existing utils-owned `astryx.dioxus.shared/` protocol and eval-safe helper are
preserved, not replaced by the React Core registry. A checked generated ESM
adapter exposes the same helper to module consumers. Generate it with
`python3 scripts/bundle_runtime_modules.py`; CI checks freshness and negative
regressions. No second runtime registry or guessed cross-copy fallback exists.
Cross-copy tests concern this Dioxus JavaScript protocol, not React interoperation
or distinct Rust crate/context versions.

wasm-bindgen does not copy transitive local module imports. Explicit references
to existing named exports retain their snippets; they create no registry or
replacement implementation. Generated assets are exercised by the compiled
example, separately from source-module browser probes.

## Repaired inherited issue: active reconfiguration during IME

Unregistering the only entry before replacing it detaches that document's
listeners and clears its composition flag. A native close request can then reach
an open dialog mid-composition. The lifecycle adapter now registers the active
replacement before removing the old entry, retaining the same token/sequence.
Inactive cleanup still removes the last entry normally. Browser coverage includes
active depth/behavior changes, continuous listener ownership and a compiled
required-to-info purpose update followed by native `cancel` during composition.
These composition/cancel events are programmatic, not a physical IME or platform
back-gesture claim.

## Remaining merge blocker: inherited cyclic ordering

The pinned stack uses a pairwise maximum scan with these comparisons:
logical depth, DOM containment, then registration sequence. The last two form a
cycle for three present equal-depth layers:

1. Register a child container.
2. Register an unrelated peer.
3. Register the child's ancestor.
4. Dispatch Escape.

The pinned scan selects the ancestor. That can dismiss a parent while its child
is still present. This was independently identified in read-only review and then
reproduced in Chrome using the actual candidate module graph. It is not a
hypothetical paint discrepancy or a waived failure.

`tests/layer_dismissal.browser.mjs` retains an explicit failing regression after
its other core/compiled cases: exactly one owner must claim the press, and that
owner must not be the ancestor. No assertion, comparator, tolerance, trace or
75-second process budget is weakened. Passing Rust/CI checks cannot authorize
merging around this browser blocker. Earlier source-derived implementation or
replay waivers do not transfer.

### Decision requested

Approve this explicit replacement policy before changing the pinned scan:

1. Consider only present entries in the event's document at the greatest logical
   depth.
2. Remove candidates that are DOM ancestors of another candidate at that depth.
3. Among the remaining independent leaf candidates, choose the greatest stable
   active-cycle registration sequence.

The proposed rule never chooses an ancestor over its present same-depth child,
uses no non-transitive sort/scan, and remains stable during active re-registration.
It changes the pinned algorithm's outcome for ambiguous mixed nesting/peer cases.
It must be approved and tested across registration permutations before acceptance.
No choice between the child and peer is silently asserted or implemented here.

## Verification limits and retained failures

Focused native Dialog/FocusTrap tests and new no-wrapper SSR tests passed, as did
WASM example checks. Existing FocusTrap, Dialog and CommandPalette browser suites
passed without removing assertions. The expanded new core/compiled matrix passed
before the final ordering regression was added; the final suite is blocked by
that retained regression. Full final checks are recorded separately, not inferred.

Failures retained in coordinator evidence include missing transitive snippets,
unsupported direct `js_sys` import (no dependency was added), eval failure after
an attempted ESM conversion of the existing helper (reverted; protocol preserved),
and the required native-boundary prevention assertion (repaired through shared
ranking). A plain `link_to!` attempt produced blob modules rather than usable
relative imports and was replaced. No CI workflow attempt is retried.

All full-parent and independent React/paint/device/speech/hydration gates remain
open. Other overlay families still have their existing dismissal channels; this
is not universal arbitration, a completed Layer migration, or hook acceptance.
Private Layer/research ancestry remains outside the main-based candidate.
