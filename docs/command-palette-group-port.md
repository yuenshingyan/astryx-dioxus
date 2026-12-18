# CommandPaletteGroup checkpoint

## Verified prerequisite follow-up

- [#512](https://github.com/yuenshingyan/astryx-dioxus/pull/512) repairs the
  document-wide AX lookup by matching scoped DOM backend IDs, restores the
  enclosing assertions, and adds trusted pointer checks. The original failure
  and exact pinned Basic labels are retained.
- [#513](https://github.com/yuenshingyan/astryx-dioxus/pull/513) adds the missing
  Typeahead-owned [static-source utility](create-static-source-port.md), including
  optional keywords, exact query trimming and explicit scope-checked callback
  adaptation without breaking the current source enum or component signatures.
  All 15 extracted checks, 1,876 Rust/doc tests and six compiled browser suites
  passed, as did both first-attempt exact-head CI events and tree/ancestry checks.

These supersede the old source-access/unrun prerequisites below, not the missing
source-backed CommandPalette parent or data-driven Group fixture. The saved
parent still requires adaptation to the current context, retained list surface,
empty-result announcements, Dialog repairs and source busy-state semantics.
No Group canonical requirement or inventory status advances for either prerequisite.

The additive parent and exact six-entry data-driven recipe were **verified merged
in [#514](https://github.com/yuenshingyan/astryx-dioxus/pull/514)**, merge
`58c40b18e47b2673076a16d259c0ab4549422b7f`. Its fresh main-based extraction passes
all 15 checks, 1,881 Rust/doc tests and 17 browsers. Both first-attempt exact-head
CI events, unchanged head, checked/proposed/actual tree equality, source fingerprint
and fetched-main ancestry passed. The original Spinner assertions now pass via
proven preview isolation from unrelated live Timer siblings, not a waiver or
threshold/budget change. [Publication proof](prerequisite-implementation/CommandPalette-parent-publication.json)
supersedes, without erasing, the [historical blocked receipt](prerequisite-implementation/CommandPalette-parent.json).
The source-backed parent/data-driven implementation gaps below are historical;
Group source-replay/Basic notification/full-parent and independent gates remain open.

## Replay publication and current feedback follow-up

[#516](https://github.com/yuenshingyan/astryx-dioxus/pull/516) verified-publishes
six exact RGBA list comparisons: Basic, composed and actual source-backed data,
each light/dark. All 15 extracted checks, 1,881 Rust/doc tests and 18 browsers
passed, followed by both first-attempt exact-head CI and head/tree/ancestry/source
checks. The unchanged source-derived reference is not executed React paint.

Basic now also uses the existing `use_toast`/`ToastViewport` APIs for all four
exact pinned callback messages. The host is application-owned beneath the example's
Neutral scope, not a new Group service or library ownership change. Diagnostic
outputs remain as labeled extras; they are no longer a substitute for the source
notification. This follow-up was verified merged in
[#517](https://github.com/yuenshingyan/astryx-dioxus/pull/517), merge
`4013e9c03e36b8a069cdbbb9be4bf21eb73a3dac`: all 15 independent checks, 1,881
Rust/doc tests and 20 browsers including Toast/useToast and six exact comparisons
pass. Both first-attempt exact-head CI events and head/trees/source/ancestry checks
passed. Bounded review supports the four exact Group details; canonical recording
now uses the narrowly approved strict historical-assignment validator, without a
report rewrite or hold release. The four exact details have separate executed
[closure evidence](prerequisite-implementation/CommandPaletteGroup.json): **2,239 →
2,235 open details**. The full parent remains unchecked. Strict closure
[#518](https://github.com/yuenshingyan/astryx-dioxus/pull/518) passed both first-attempt
exact-head CI events and checked/proposed/actual tree plus fetched-main ancestry
checks. [Publication proof](command-palette-group-integration.json) supports the
separate **219/261 inventory ledger**, not full parent/independent acceptance. [Feedback evidence](prerequisite-implementation/CommandPaletteGroup-feedback.json).

## Historical implementation checkpoint

Compared Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `CommandPaletteGroup` source and API doc, the parent palette's grouping logic, `CommandPaletteList`, `CommandPaletteItem`, and both Group template docs and implementations.

## Implemented

- **03 — CommandPaletteGroup — Basic:** Navigation and Actions now use the real `CommandPaletteList`, `CommandPaletteGroup`, and `CommandPaletteItem` components rather than native button stand-ins.
- **04 — CommandPaletteGroup (composed form):** The showcase composes Recent Files, Commands, and Preferences using the six pinned command labels and values. The pinned template metadata describes both forms, but its implementation only renders the data-driven form. Both standalone demos report the activated value inline instead of showing a Toast. The standalone items support pointer activation; composite keyboard navigation belongs to the parent palette.

## Existing behavior / verification only

- **01:** There is no visual variant. The heading string supplies the visible heading and default accessible group name. The heading itself is hidden from the accessibility tree to avoid repeating that name. Root `class` and `style` provide the layout customization counterpart to `xstyle`; the root and heading retain distinct styling targets. The caller can override the root role and name.
- **02 (composed form):** The group wraps command items without owning their activation or persistent selection. SSR coverage checks the listbox, named group, hidden heading, item states, and root customization. The browser regression checks the group layout, accessible option names, and activation without a change in persistent selection. Rust, browser, and visual verification remain unrun for this revision. The checklist remains open.

## Blocked integration

- **02 and 04 (data-driven form):** The parent-palette implementation on `0109c0f` (`agent-04/command-palette`, also in `b8eb2db`) already groups source entries by `TypeaheadOption.group`, its equivalent of `auxiliaryData.group`. It is not in this worktree's base. Reusing that implementation rather than duplicating it requires changes outside this assignment in `src/lib.rs`, `src/typeahead/base_typeahead.rs`, `src/typeahead/base_typeahead/search.rs`, `src/typeahead/mod.rs`, and `src/typeahead/types.rs`. The data-driven half of the showcase is pending that integration.
