# useTableSortableState

Compared against [Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e): `packages/core/src/Table/plugins/sortable/{useTableSortableState.tsx,useTableSortableState.doc.mjs,useTableSortableState.test.tsx,useTableSortable.tsx}`, `packages/core/src/Table/useTableSortable.doc.mjs`, `packages/core/src/i18n/useCollator.ts`, and the `useTableSortableStateHookUsage` catalog template. No existing sortable-state implementation or saved port was found.

## Implementation

- **01–02:** `TableSortOwnership` is either uncontrolled (empty by default, a seed is read only on mount) or controlled (current sort plus required callback). In controlled mode the caller can decline a request. Sort entries use the two directions, with priority given by array position and an empty array meaning no sort.
- **03–04:** Managed sorting clears on the third activation by default. Setting `allow_unsorted_state` to false cycles back to ascending. Shift activates a tiebreaker only when multi-sort is enabled; it appends, steps in place, or removes that entry. An ordinary activation replaces the array. The bare constructor defaults to *not* clearing, as requested and documented in the upstream bare API; the pinned TSX itself falls back to `true`.
- **05–07:** Share immutable rows as `Rc<[T]>`. The hook reuses the sorted allocation until input identity, sort, or locale changes; an empty sort reuses the input allocation. Stable ties keep input order. The row accessor replaces JavaScript property lookup. Numbers compare numerically, and text uses `Intl.Collator` with `numeric: true` in the active browser provider locale. `Missing` represents null/undefined and groups with NaN, last in ascending and first in descending. A custom ascending comparator overrides that key's default comparison, including missing handling, and is reversed for descending. Replace the input allocation if changing only the comparison rules should invalidate `sorted_data`.
- **08–09:** Read `sort`, render `sorted_data`, and pass `sort_config` to `use_table_sortable`. Because the current Rust Table accepts caller-built headers, place `TableSortHeaderCell` in the header row rather than supplying a sortable column schema. The adapter handles native header activation, indicators, and priority descriptions. `apply_sort` on the current result can sort a second source, subset, or individual tree sibling group without mutating it. For server-paginated data use `UseTableSortableConfig::new` and `use_table_sortable` directly: request the new sort from the server and display the server's rows unchanged.

**Status rank pattern:** `config.comparators.insert("status".into(), Rc::new(|left, right| left.status.rank().cmp(&right.status.rank())));` where `rank()` returns the application's ascending rank. The Rust regression uses queued → running → complete as a tiebreaker.

**Named example:** **useTableSortableState — Multi-Sort Orders** retains the pinned orders, right-aligned totals, and live sort readout. Activate Customer, then Shift+click Total. The separate locale fixture switches one mounted table between Swedish and German.

## Verification only (open)

- `tests/use_table_sortable_state.rs` covers state ownership and seeds, clearing versus wrapping, one-key and ordered tiebreaker sort, numeric/missing values, stability and input immutability, comparator reversal, sorted-output reuse, and sorting another sibling set.
- `tests/use_table_sortable_state.browser.mjs` covers DOM row order, native Enter activation and retained focus, Shift+click append/step/remove, ordinary replacement, `aria-sort`, accessible names and priority descriptions, numeric text, and re-sorting on a live provider-locale change.
- The Rust and browser tests are unrun. Compare the named example with the reference for narrow widths, RTL, Neutral light/dark, glyph alignment and focus; verify priority/direction announcements with a screen reader manually. Asset regeneration is coordinator-owned.

## Closure follow-up: requirements 01–04

Reviewed the implementation at saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(no sortable implementation/test differences from the current baseline), recovery notes,
and pinned upstream state-hook source, sortable source, and state-hook documentation.
No production changes were needed. Controlled ownership is an enum alternative requiring
its callback, so a simultaneous controlled/default seed is intentionally unrepresentable.
The test probe keeps an unused seed to verify that controlled initial state wins.

Extended `tests/use_table_sortable_state.rs` with controlled-on-mount rejection/acceptance,
explicit default flag assertions, managed non-clearing cycles, direction spellings,
and Shift primary stepping/removal plus ordinary replacement. Exact sort arrays and row
orders are asserted, not merely the existence of controls. Existing tiebreaker tests and
`tests/use_table_sortable_state.browser.mjs` cover Shift append/step/remove and ordered ties.
See `docs/closure-evidence/useTableSortableState-closure-01.json` for assertion mapping.
Rustfmt, browser JavaScript syntax, evidence JSON parsing, and diff whitespace checks were
run for this follow-up; Cargo and browser execution are explicitly delegated to the
coordinator. No visual, device, or spoken-output verification is claimed by this follow-up.

## Closure follow-up: requirements 05–08

Reviewed `AGENTS.md`, recovery notes, the saved result at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (production hook unchanged), and pinned
upstream `useTableSortableState.tsx` and `.doc.mjs`. Existing production behavior
was retained without changes.

Extended `tests/use_table_sortable_state.rs` to assert sorted-copy allocation versus
input identity, cached allocation/no repeated comparisons, complete input field
preservation (including NaN bits), independent subset tie order, sibling sorting,
empty and unsorted `apply_sort`, and `sort_config.sort == sort`. Explicit null and
undefined equivalents (`Missing`) and NaN retain their mutual order in both
directions. Status ranks override a missing accessor and reverse only that key;
an unconfigured numeric key still uses its default comparison. Extended the existing
browser suite with exact German descending and Swedish descending row orders after
live provider changes, then restoration of original input order on clearing.

Evidence and executable suite names are in
`docs/closure-evidence/useTableSortableState-closure-05.json`. Rustfmt, JavaScript
syntax, JSON parsing, and whitespace checks were run; Cargo and Chrome were not run
as instructed and remain coordinator-owned. No appearance, manual device, or spoken
output claim is made. Requirement 06 has browser assertions but native locale parity
remains **BLOCKED** on approval of a native collation backend and permission to change
`Cargo.toml`/`Cargo.lock`; the locale-independent native fallback is not parity.

## Closure follow-up: requirement 09

Reviewed the saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (no
production-hook diff), recovery notes, and pinned upstream state-hook source and
documentation. Local-only behavior and the server-side bare-plugin guidance already
exist, so production code is unchanged.

Added `tests/use_table_sortable_state_closure.rs`: the local test asserts the exact
full sorted dataset before caller pagination and unchanged source rows. The server
fixture uses only `UseTableSortableConfig::new` and `use_table_sortable`; it asserts
an exact sort request, unchanged rendered rows while waiting and after accepting
sort state, then renders a caller-supplied replacement page in server order without
local sorting. No network operation is owned by the plugin. Evidence mapping is in
`docs/closure-evidence/useTableSortableState-closure-09.json`.

Rustfmt, evidence JSON parsing, and whitespace checks were run. Cargo and Chrome
were not run as instructed; executable Rust suites are declared for the coordinator.
No appearance, manual device, or spoken-output comparison is claimed for this
data/ownership requirement.

## Limits / blockers

- Native/SSR has deterministic natural text order, not locale-aware `Intl.Collator` parity. Exact native parity needs an approved collation backend (a dependency would require changes to out-of-scope `Cargo.toml` and `Cargo.lock`). Applications can supply per-key comparators when they need the same order across runtimes.
- The upstream bare plugin's automatic header transformation, context-menu actions, and component icon slot are outside this state-hook assignment. The opt-in header adapter is not a full bare-plugin port.
