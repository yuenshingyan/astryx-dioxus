# useCombobox closure audit (:09–:11)

Assignment: `useCombobox-closure-09`. Status: **BLOCKED**, not closure evidence.

## Sources and recovery reviewed

- Read `AGENTS.md`, `docs/queue-recovery.md`, `docs/selector-port.md`, and
  `docs/typeahead-port.md` in this worktree.
- Requested saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` changes only
  Stack Toast verifier scripts; it contains no `use_combobox` implementation.
- Reviewed the actual hook recovery `03224b9a367d603fc870c8cbe44fe472283a3b28`
  and its port notes. That recovery contains the original hook, field fixture
  and tests, but is not integrated into this assignment's base `fc0b1664`.
  The queue records for the earlier :01 and :05 attempts report a failing
  Typeahead browser suite, not a verified integrated hook. Do not treat the
  reported Rust results from those attempts as results on this worktree.
- Read pinned upstream at `476a3153417dbf75c565f7df05b0784e94ddd59e`:
  `packages/core/src/Selector/hooks.ts`, `useCombobox.doc.mjs`, and
  `packages/cli/assets/templates/blocks/components/Selector/` files
  `useComboboxHookUsage.tsx` and `useComboboxHookUsage.doc.mjs`.

## Current implementation audit

The base has no `src/utils/use_combobox.rs`, `src/utils/use_combobox.js`,
`examples/showcase/use_combobox.rs`, or `tests/use_combobox*`. A search of `src/`
finds neither `use_combobox` nor `useCombobox`. Existing Selector navigation is
not a standalone public hook. Restoring the entire failed :01/:05 recovery
would repeat overlapping work rather than verify an existing implementation.
No production code was changed here.

### useCombobox:09

Upstream's manual handler calls `onClear` for Delete and Backspace only when
closed, nonsearch, enabled, with a value and callback. Its documentation
requires `useTypeahead` to run first and fallback to hook keys only when not
handled. These branches exist in the saved recovery, but no executable
`use_combobox` suite exists in this base. No callback-count or key-dispatch
assertions were executed here.

Prerequisite: coordinator integrates the recovered standalone hook and its
focused suites (resolve the earlier recovery failure), then supplies that base
for focused clear-key matrix and typeahead-first/fallback assertions.

### useCombobox:10

Upstream's Assign To Field callback filters teammates, sets the first enabled
index (or -1), and announces changed-query counts or the visible empty wording
through `useAnnounce`. Its empty text is a sibling of the listbox. The recovered
example demonstrates this, but is absent here. No new-query index, polite
live-region, or listbox-child assertions can currently exercise this hook.

Prerequisite: integrate the hook and caller fixture before extending executable
query/count/empty-state/non-option-control assertions.

### useCombobox:11

Upstream owns the hook under Selector and the named template is
`useComboboxHookUsage` / “useCombobox — Assign To Field”. The recovered example
is instead mounted under Typeahead and uses a native styled input. Inspection
of `src/text_input/component.rs` confirms that TextInput accepts `onkeydown`
but exposes neither native attribute spreading for role/active-descendant nor
an input blur callback. `docs/selector-port.md` already records this blocker.
Absence of hook-directory metadata alone does not complete this requirement.

Prerequisites: approval and an expanded allowlist for
`src/text_input/component.rs` (and its public re-export/tests as needed) to
forward combobox attributes and blur to the actual input, and
`examples/showcase/selector.rs` to register the named example under Selector.
Then verify input-focus arrows/Enter/Escape, empty headless rendering, in-flow
results and dialog usage. Do not silently substitute a native field or change
upstream ownership boundaries.

## Verification boundaries

Existing executable coordinator suites declared in the evidence JSON are Rust
`use_typeahead` and browser `use_typeahead`; they test the shared dependency,
not the missing standalone hook. For example, Rust
`defaults_require_only_labels_and_match_callback` asserts reset defaults and
headless SSR safety; `country_example_keeps_dom_order_and_separates_focus_from_selection`
asserts country order and independent selection. Neither proves :09–:11.

No Cargo, Chrome, server, manual device or spoken-output checks were run.
No screenshot/reference comparison was performed and no appearance parity is
claimed. No visual closure should be inferred from the source/DOM audit.
