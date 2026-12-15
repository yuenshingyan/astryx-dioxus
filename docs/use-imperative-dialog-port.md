# useImperativeDialog: additive core recovery

This is a Dialog-owned prerequisite recovery, not a completed migration or full source-parity claim.
The original `docs/prerequisite-reviews/useImperativeDialog.json` remains unchanged.

## Source and compatible contract

The core, original assertions and functional fixture were recovered from
`c1c90e203e065751729d1d2b21b510c8e849d59c`.
The review compares them with upstream pin `476a3153417dbf75c565f7df05b0784e94ddd59e`,
including `Dialog/useImperativeDialog.tsx`, its documentation and Dialog context.
The hook remains Dialog-owned. Generic resets and entrance helpers remain Layer-owned.

- `use_imperative_dialog()` starts closed with empty arbitrary Dioxus Element content.
  Its return value provides `show`, `hide`, `is_open` and `element`.
  Callers render `element` in the component that owns the hook.
- `use_imperative_dialog_with_options(default_options)` adds presentation defaults.
  `show(content, None)` replaces content without changing stored options.
  `hide()` retains content and options. Copyable callbacks support event handlers.
- Initial defaults are stored once. Current defaults are overlaid with stored options each render.
  Initially supplied fields keep precedence when defaults change.
  Initially omitted fields follow current defaults until a show patch stores them.
- `None` means omitted/retain, not clear. Explicit false, zero and empty strings remain real overrides.
  Position is replaced as a whole. No new clear-field policy is introduced.
- Attributes patch by name and namespace. Existing Dialog-owned filtering remains intact.
  Visibility, dismissal callbacks and children stay excluded from presentation options.
  All three original compile-fail assertions remain.
- Geometry, purpose, padding, inline mode and naming delegate to the existing Dialog.
  The hook adds no controller, timer, focus owner or context.
  The later approved [automatic naming core](dialog-naming-port.md) preserves omission
  and names from an own rendered Header; content without a title needs an explicit name.

The coordinator registered the module and exports, including existing `DialogPosition`.
That initial additive recovery changed no existing Dialog prop or field type.
The later approved [naming slice](dialog-naming-port.md) changes `Dialog.label` to
`Option<String>`; existing string RSX remains valid.

## Functional fixture and checks

The saved lifecycle/purpose/variant showcase is mounted separately as
`ImperativeDialogExamples`. It has an explicit accessible name.
It does not replace the older source examples that require further prerequisites.

`tests/use_imperative_dialog.rs` retains all saved core assertions and adds:

- All eleven padding steps through show/hide/reopen.
- Omitted padding versus explicit zero, zero dimensions and empty class.
- Attribute replacement/retention by name and namespace, including duplicate patch keys.
- Rejection of Dialog-owned attribute overrides.
- Changing defaults versus initial/stored precedence.
- All purpose attributes and four logical offsets.

`tests/use_imperative_dialog_closure.browser.mjs` retains the saved functional matrix:
initial closed state, arbitrary content, replacement, hide/reopen, retained options,
Info/Form/Required dismissal and fullscreen geometry. Foreground readiness was added.
The original fullscreen tolerance remains below one pixel.
Form protects backdrop dismissal before and after editing. Required still blocks implicit exits.

Local evidence passed:

- Seven hook Rust tests and its three compile-fail exclusions.
- Current Dialog, Dialog closure, DialogHeader and AlertDialog Rust regressions.
- Current Dialog/header/alert and recovered imperative lifecycle browsers.
- All 77 private library tests, including existing position validation.
- Strict focused Clippy, no-default-feature library check, formatting and CSS bundle check.

The combined focused run contains 38 tests across nine targets, plus 22 rustdoc tests.
The full local Rust suite was not rerun. Full exact-head CI remains required before merge.

## Entrance-only follow-up

The separate [Layer entrance receipt](prerequisite-implementation/layer-entrance-input.json)
records the later implementation and its checks without replacing the earlier
38-test recovery record. A sibling owner-lifetime fixture adds actual mounted
hold/keyboard/release/unmount/remount coverage without expanding the original
functional recipe boundary. ProgressBar's unchanged idle-trace budget failed on
both the changed tree and untouched main; it remains recorded, not passed.

## Local source-recipe recovery after the review run

The [post-review local follow-up](post-review-local-followup.md) restores the two
MyContent/bash patterns and separate `tests/use_imperative_dialog.browser.mjs`
alongside the original functional matrix. The new receipt records 63 focused Rust
tests, 77 units, 22 rustdoc and 20 browser suites, including source-example naming,
reset/geometry and mixed-input checks. No library/API/ownership change was needed.
The suite mixes trusted CDP delivery with explicit synthetic/AT-style checks; it
is not physical input, speech or independently executed upstream appearance proof.
All initial failures are retained. Remote CI/push/merge were not attempted.

This is coordinator-local recovery, not an applied result for the held queue draft.
The original seven-test/38-test receipts above stay historical and unchanged.

## Explicit remaining prerequisites

- Deterministic hydration/cross-bundle naming identity and independent naming/speech gates.
  The [automatic naming core](dialog-naming-port.md) now covers owned title IDs,
  dynamic synchronization, explicit precedence and retained focus ownership.
- A complete Layer provider-boundary audit and cross-copy reset-registry parity.
  The [named text/structure CSS resets](layer-resets-port.md) now apply to both
  Dialog modes under their Layer owners; the existing context chain is unchanged.
- Full Layer input-hold and modalOutlet dependency reconciliation.
  The [entrance-only prerequisite](layer-entrance-input-port.md) now supplies native
  Dialog viewport holds and scoped shared-input wiring. It does not supply
  dismissal/focus/inert, hosting or the full Layer lifecycle. The older Dialog-local
  hold implementation was not copied wholesale.
- Independent source/device/appearance verification of the locally recovered MyContent
  and bash CodeBlock examples. Their separate original browser now coexists with
  the functional matrix; do not recover the same fixtures again.
- Current closed-inline hidden DOM versus upstream null behavior needs separate compatibility assessment.
- Full naming/reset/hold/mixed-input and shared-consumer verification.
- Independent executed-upstream paint, physical touch/pen, cross-engine behavior, actual speech and parent review.

No original failure, exit-143 interruption, assertion, checklist box or parent hold was cleared.
No dependency, suppression, retry, comparator, cascade-order or ownership change was added.
The inventory remains unchanged until the enclosing recovery contract is satisfied.
