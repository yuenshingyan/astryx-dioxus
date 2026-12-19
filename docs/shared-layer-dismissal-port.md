# Shared Layer dismissal prerequisite

This bounded prerequisite supplies a Layer-owned dismissal stack and private
lifecycle adapter, additive DOM-free `LayerDepthProvider`, and the existing
FocusTrap/Dialog Escape integrations. It does **not** complete Layer,
`useLayerDismissal`'s public Rust API, the context-layer renderer, anchored hints,
`useKeyboardHint`, or universal overlay arbitration. No requirement checkbox,
integration count, report/result, queue assignment, archive or hold changes.

## Ownership and compatibility

The implementation follows upstream revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`'s Layer stack, dismissal lifecycle,
independent depth context and utils-owned IME/shared-realm helpers. FocusTrap and
Dialog keep their own bindings and native behavior. Depth is not combined with
scoped content, theme, inset or toast contexts. Existing prop shapes remain.

FocusTrap retains its public focus-inside Escape contract using a live presence
predicate. That adapter is deliberate, not complete source equivalence. Tab
navigation/focus restoration and every original browser assertion are retained.
Dialog owns `cancel`; the stack owns ranking. Stack close decisions use the
Dialog's native `requestClose()` channel when available, retaining existing cancel
observers and caller-controlled refusal. The capability fallback emits one explicit
synthetic cancel notification; it is not reported as a trusted native event. Both
paths are tested. Inline dialogs opt out. A required Dialog performs native-boundary
prevention through the shared dispatcher only when it is topmost, so a registered
child can consume the first Escape.

The existing `astryx.dioxus.shared/` namespace and eval-safe helper remain intact.
A generated ESM adapter exposes that same helper; run
`python3 scripts/bundle_runtime_modules.py` after editing its source. CI checks
freshness and missing/edited-output regressions. Cargo builds need no generator.
Explicit wasm-bindgen references retain the original-owner module dependencies
in local snippets, without an additional runtime registry. Cross-copy testing
covers this JavaScript protocol, not React Core or distinct Rust context versions.

## Approved ordering correction

The pinned pairwise maximum scan is non-transitive when containment and activation
sequence disagree. The retained failed case registered child, unrelated peer,
then ancestor at equal depth and dismissed the ancestor. Its original failure,
read-only review and blocked draft remain in [draft history](shared-layer-dismissal-draft.md)
and the immutable `f1485505f3de80f4917572fe9b33b2ecae7e3da5` Git tree.

The user directly continued after the explicit replacement-policy question.
The implemented rule is now:

1. Select present entries in the event's document at the greatest logical depth.
2. Exclude candidates that are DOM ancestors of another candidate at that depth.
3. Select the newest stable active-cycle sequence among the remaining leaves.

Each eligible container is read once per decision. Equal/null containers remain
independent sequence candidates. Absent or disabled entries do not exclude a
parent. Greater logical depth wins before containment. Active reconfiguration
retains identity/sequence; an inactive-to-active cycle gets a new identity.
No modality preference, non-transitive sort or pairwise winner scan is used.

This is an explicitly approved behavioral correction, not a claim that the
pinned algorithm was reproduced unchanged. It changes no shared-state shape or
existing namespace. Leaf filtering is quadratic in the number of maximum-depth
candidates; stack sizes are not capped, and no test budget is increased.

## Continuous active composition protection

Replacing the document's only active registration by unregistering first clears
its composition flag and listeners. The lifecycle adapter registers the new
entry with the same identity before removing the old entry. Continuous active
reconfiguration therefore preserves IME protection; final inactive/unmount
cleanup still releases listeners and composition state normally.

## Verification boundaries

`tests/layer_dismissal.browser.mjs` retains all earlier cases and the original
ancestor guard, then strengthens that case with the exact approved peer winner.
Its 102 additional ordering cases cover every three-entry registration and
active-replacement permutation, fresh active cycles, four-entry chains, depth,
absent/disabled entries and equal/null containers. They use production source
modules in real documents, separately from compiled Rust/Dioxus bridge cases.

Compiled cases exercise nested/required/controlled dialogs, callback replacement
without remount, same-render logical nesting, native close requests and owner
cleanup. Synthetic composition/cancel events are explicitly programmatic, not
physical IME or platform-back proof. Existing native/SSR and consumer browser
suites remain separate from source-module probes. Passing build CI alone never
authorizes acceptance of a failing browser case.

The [verification record](prerequisite-implementation/Layer-dismissal-verification.json)
records executed checks and source hashes. Both exact-head first-attempt CI events,
checked/proposed/actual tree equality and fetched-main ancestry remain mandatory
for publication. No suppression, automatic retry, weaker assertion/comparator,
trace filtering, tolerance increase or 75-second browser-budget change is allowed.

Other overlay families still have their existing dismissal channels. This does
not establish complete inter-family behavior, independent React/paint parity,
physical-device input, speech, cross-crate context interoperability or hydration.
Private Layer/research ancestry is not part of the main-based contribution.
