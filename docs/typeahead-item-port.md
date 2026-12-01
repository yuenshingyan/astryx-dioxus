# TypeaheadItem

Compared with Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: the TypeaheadItem source, component docs and spec, the parent render and grouping paths, and both named catalog templates.

## Implementation

- **02:** `TypeaheadItem` now consumes the quoted RSX attribute `"group"` without rendering it or changing its public props shape. The existing `TypeaheadWithOptions` groups source results by `TypeaheadOption::group`, the Rust equivalent of `item.auxiliaryData.group`. It owns the listbox option, not the item content.
- **03 — TypeaheadItemBasic:** The Assignee field uses a custom `render_item` that reuses `TypeaheadItem` for a secondary role description. It offers three people on focus and filters by name.
- **04 — TypeaheadItemShowcase:** The Assignee field uses the same layout with a medium `Avatar` before the label. It offers the first four people on focus and can search all five. Each field has its own caller-controlled selection. Both examples enable focus suggestions explicitly so the template bootstrap data is reachable.

## Verification only

- **01:** No visual variants. The existing required label content, optional leading artwork and description, and half-opacity disabled state were not reimplemented. The content adds no option semantics or tab stop. A supplied replacement element renders directly and owns its attributes, matching the pinned implementation.
- **02:** The existing default renderer and `TypeaheadWithOptions` custom renderer were reused. `tests/typeahead_item.rs` covers the label-only default in `BaseTypeahead` and the ignored `"group"` attribute. `tests/typeahead_item.browser.mjs` exercises the two interactive examples and retains the narrow RTL, dimming, and accessibility checks.
- Focused rustfmt, JavaScript syntax, and diff whitespace checks passed. Rust compilation, SSR execution, browser and published visual comparisons, and manual assistive-technology verification were not run in this worktree. The checklist stays open.

## Blocked parity

- **02:** The legacy standalone `BaseTypeahead` (`src/typeahead/base_typeahead.rs`) accepts only `BaseTypeaheadOption` local entries, which cannot carry source groups. Grouping is available through `TypeaheadWithOptions`, where only contiguous groups are labeled so later results do not reorder rows already shown. Full parity on the legacy standalone surface needs a separate API decision, not a change to `TypeaheadItem`.
