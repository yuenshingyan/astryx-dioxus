# useTablePagination bounded port

Published in [#506](https://github.com/yuenshingyan/astryx-dioxus/pull/506), merge
`036c06f5e986e9014dac200df04dc0b84cf823bf`. Both first-attempt exact-head CI
events, unchanged head, checked/proposed/actual tree equality and fetched-main
ancestry passed. [Integration proof](use-table-pagination-integration.json)
records **215 → 216**. Seven details are checked; the full-migration parent,
independent paint/device/speech and hydration gates remain open.

Source: Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`,
`Table/plugins/pagination/useTablePagination.tsx`, `Table/useTablePagination.doc.mjs`
and `Table/types.ts`. All three cached files were byte/Git-blob verified against
pinned GitHub metadata; hashes are in
[the acceptance plan](prerequisite-implementation/useTablePagination-acceptance.json).
Saved implementation/assertion histories `c105df669`, `ab04da3b5`, `f9e49b117` and
failure `89855c716` remain history, not substituted runtime acceptance.

## Public API and approved compatibility break

`use_table_pagination(UseTablePaginationConfig)` returns a stable, Copy
`TablePagination` handle. Call it on each render with current controlled inputs,
then pass it through `TablePlugins { pagination: Some(plugin),
..TablePlugins::default() }`. The hook and composition remain under the Table
pagination plugin owner. Existing `PaginationWithOptions` owns the actual
controls; Table places them outside its shared scroll viewport. No dependency,
TableProps field, browser bridge, transport, row slicing or row ownership is added.

The user explicitly approved adding `pagination: Option<TablePagination>` to the
existing public, exhaustive `TablePlugins`. This breaks external exhaustive
literals; add `pagination: None` or `..TablePlugins::default()`. The two existing
infinite-scroll showcase literals and one test literal were migrated. Default
still means no pagination. `Clone`, `Copy`, `Default` and `PartialEq` remain.
This approval is not permission for other breaking changes or gate waivers.

Defaults: page size 10, Pages, Below, Center, medium control density and localized
`Table pagination`. Both gives distinct localized top/bottom landmark names.
Variant None is arrows-only; position None removes automatic wrappers entirely.
Page and size callbacks request changes; callers may refuse or defer committing.
The same handle receives new options, new callback captures and replacement
callback handles. Rows remain exactly those passed by the caller.

`TablePaginationTotal::{Items, Pages, Unknown { has_more }}` makes conflicting
known totals/cursor flags unrepresentable. The source implementation gives an
explicit totalPages precedence, contrary to one comment; that conflict cannot
occur in this API. Zero pages retain the source transform's empty wrappers while
shared Pagination renders no navigation. Exactly one known page returns the
viewport unchanged. Unknown exhausted totals retain bounded previous/next
controls rather than inventing a total.

Page zero normalizes to one. Finite page sizes floor and clamp to the positive
u32 count domain; nonfinite sizes use 10. Zero size options are discarded. This
Rust numeric domain is not JavaScript's entire numeric range. Unlisted current
sizes need not become offered choices; selector rollback/display belongs to the
existing Selector. Supplied options 7 and 11 are item counts, not visual sizes.

## Executed behavior

SSR covers the full five-display/four-position/three-alignment matrix, defaults,
known/unknown/empty/single totals, boundary coercion, localization, density,
source wrapper placement and unchanged caller rows. Existing Table,
infinite-scroll, Pagination and selection contracts are checked alongside it.

Compiled Chrome checks preserve the recovered assertion union: caller-sliced
client/server fixtures, cursor progression/exhaustion/backtracking, page-size
resets, persistent selection across pages, above/below/both positioning, spacing
token use, exact authored alignment and real movement. Distinct default/custom
landmarks are checked against scoped AX nodes, not global name matches. A separate
13-row fixture verifies that pagination does not transform the supplied rows.

Live diagnostics cover slot/options/locale changes, stable plugin identity,
callback capture updates and actual handler replacement, refusal/deferred page
and size commits, callback size-before-page order, native trusted mouse and
keyboard commands, native size-selector typeahead, slot removal/remount and
actual hook-owner teardown/recreation. Test media/DOM/AX/CDP input is not physical
hardware, speech or independently executed React paint.

## Preserved development failures and limits

- Recovered SSR text counting included the shared Selector's empty placeholder
  as well as its actual current-value option. Assertions now count exact offered
  values, retaining exactly two controls and two options for each requested count.
- Saved CSSOM assertions expected computed `flex-start`/`flex-end`. Chrome 159
  returns `flow-start`/`flow-end` while preserving the authored values. An
  independent, port-free flex probe proves both exact serializations and exact
  0/100px placement. Tests assert authored and computed values plus the original
  movement; no tolerance, paint comparator or layout requirement is widened.
- A probe initially preceded document readiness; explicit fixture mount is now
  required. The original null-body failure remains recorded.
- End/Space/Arrow/Enter transport did not change either a plain independent
  select or the fixture, despite trusted, unprevented key events. Trusted native
  typeahead changes both to 11 and emits actual input/change events. Native
  picker-menu arrow behavior is not claimed; no simulated change is described
  as native. Separate simulated changes explicitly test controlled rollback.

All original failures/audits and immutable archives remain. No retry policy,
budget increase, diagnostic suppression, dependency, parent closure or hold
release is included. The unrelated TopNavMenu failed-Basic partial-merge waiver
is not used here. ButtonGroup/ProgressBar historical failures remain unresolved.
