# TypeaheadItem

Compared with Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: the TypeaheadItem source, component docs and spec, the parent render and grouping paths, and both named catalog templates.

## Implementation

- **02:** `TypeaheadItem` now consumes the quoted RSX attribute `"group"` without rendering it or changing its public props shape. The existing `TypeaheadWithOptions` groups source results by `TypeaheadOption::group`, the Rust equivalent of `item.auxiliaryData.group`. It owns the listbox option, not the item content.
- **03 — TypeaheadItemBasic:** The Assignee field uses a custom `render_item` that reuses `TypeaheadItem` for a secondary role description. It offers three people on focus and filters by name.
- **04 — TypeaheadItemShowcase:** The Assignee field uses the same layout with a medium `Avatar` before the label. It offers the first four people on focus and can search all five. Each field has its own caller-controlled selection. Both examples enable focus suggestions explicitly so the template bootstrap data is reachable.

## Verification only

- **01:** No visual variants. The existing required label content, optional leading artwork and description, and half-opacity disabled state were not reimplemented. The content adds no option semantics or tab stop. A supplied replacement element renders directly and owns its attributes, matching the pinned implementation.
- **02:** The existing default renderer and `TypeaheadWithOptions` custom renderer were reused. `tests/typeahead_item.rs` covers the label-only default in `BaseTypeahead` and the ignored `"group"` attribute. `tests/typeahead_item.browser.mjs` exercises the two interactive examples and retains the narrow RTL, dimming, and accessibility checks.

## TypeaheadItem-closure-01 evidence

- No production behavior or CSS changes were needed. `tests/typeahead_item.rs` adds exact rendered equality between the default label-only item and one with explicit `is_disabled: false` and a supplied `"group"`.
- `tests/typeahead_item.browser.mjs` now checks that a grouped source creates a named parent for Bob and Charlie while Alice stays ungrouped. It compares the default row content with the Basic custom renderer's labels, descriptions, and absence of avatars. The existing interactive assertions cover both named recipes, and the narrow RTL assertion checks half opacity and ellipsis.
- `tests/typeahead_item_closure.browser.mjs` compares decoded RGBA pixels against the [pinned upstream row reference](../tests/fixtures/typeahead-item-closure/README.md): the three Basic rows, four Showcase rows with medium avatars, and one narrow disabled RTL row. This is row-content evidence only, not field or popup parity.
- The first integration raster run captured the showcase page background instead of the fixed white stage. The suite now crops decoded viewport screenshots so a focus-induced page scroll cannot offset the crop. It checks that both rasters start on the white stage, contain ink, and match pixel-for-pixel. The coordinator will rerun the raster suite.
- Reference generation, focused rustfmt, JavaScript syntax, JSON and diff whitespace checks ran locally for the original contribution. No Cargo or Chrome checks were run in this worktree for the repair. No manual device or spoken-output verification was performed.

## Blocked parity

- **02:** The legacy standalone `BaseTypeahead` (`src/typeahead/base_typeahead.rs`) accepts only `BaseTypeaheadOption` local entries, which cannot carry source groups. Grouping is available through `TypeaheadWithOptions`, where only contiguous groups are labeled so later results do not reorder rows already shown. Legacy standalone grouping needs approval for an additive grouped-search API, or a decision that the source-aware `TypeaheadWithOptions` surface satisfies this requirement. The pinned parent also combines noncontiguous groups and moves ungrouped source results first; matching that ordering is a parent-owned behavior decision.
