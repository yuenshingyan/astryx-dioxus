# Power Search: configured-field checkpoint

`PowerSearchWithConfig` extends the original text/enum `PowerSearch` without replacing its props. The filter list is controlled: store each `on_change` event's `filters`. A sheet edits a private draft and publishes the operation snapshots, in order, at Done. Clear-all emits one remove event with the first removed index and preserves read-only filters. A draft is not replayed against a different caller-owned baseline.

## Saved-work recovery

The coordinator retained both saved enclosing suites rather than selecting one
revision and losing assertions. `power_search_closure` covers controlled callback
sequences, protections, status/size/placement, autofocus and adaptive modes;
`power_search_recipes` covers the four actual recipes, initial tokens, editor
kinds and generated AND filtering. All ten Rust tests, strict focused Clippy and
all three browser suites passed. The controlled fixture is mounted under the
existing PowerSearch showcase owner.

Foreground/focus and fixture-root readiness now precede native interaction.
Filter editors are scoped to their owning recipe and their anchor ownership is
asserted. Newly reached saved code assigned through optional chaining, which is
invalid JavaScript; mutations now use a resolved local input after the same
readiness check. The visible-label Token action is selected by exact content,
not a redundant aria-label that its native accessible-name contract does not
require. No production implementation, expected filter/count/event value,
comparator, suite budget or retry policy changed. Results supplement historical
failures in `saved-contribution-recovery.json`; independent appearance, theme
adaptation, device/speech and parent gates remain open.

## Pinned source comparison

Reviewed Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `PowerSearch.tsx`, `PowerSearchBottomSheet.tsx`, `PowerSearchEditPopover.tsx`, `PowerSearchValueEditor.tsx`, `types.ts`, the date/label helpers, the compact-touch policy, and the PowerSearch templates and config generator. `menuWidth` sizes the main Tokenizer search popup; `maxSearchResults` limits nonblank main searches; `maxOperatorMenuItems` goes through `maxMenuItems` to string/entity value suggestions, **not** to the operator picker. Empty field browsing is capped at 1,000. There is only one prop per control.

## Implemented in this pass

- **05, 13, 18:** Popover token overflow reuses Tokenizer's inline/layer measurement and focus behavior. The sheet trigger ignores overflow and menu width and warns in debug builds if supplied. String-list suggestions now receive the value-suggestion cap; enum-list choices are not subject to it.
- **06–10, 14:** Added typed absolute, relative, range, and nested clauses. Nested groups compose the configured field/operator/value editors and protect read-only children. Date ranges preserve `NOW`, absolute Unix seconds, or relative offsets with an optional anchor key. As in the pinned resolver, the anchor is retained in the value but resolution is relative to the supplied evaluation time. Range presets retain their typed endpoints; named relative presets accept the relative editor's offset keys (for example, `7d_ago`).
- **07:** List operators can opt into regex-separated paste and sorting without changing stored string/entity discriminants. Restricted lists only accept pasted tokens that match caller-supplied choices. Invalid regexes leave ordinary paste alone.
- **14:** The browser WASM date adapter uses IANA wall-time conversion and compatible DST disambiguation. Dates without times use the specified zone or UTC; date-time uses the specified zone or the viewer's zone. Localized token labels follow the provider locale (including its `-u-ca-…` extension); this does not change Unix-second values. SSR uses a stable epoch-seconds label until mounting.
- **11, 23, 25:** Added the Books and Filtered Directory tables, using generated operators, typed row projections, AND filtering, and live counts. The Rust composition is `use_hook` with `PowerSearchConfiguredField::table_*` and `PowerSearchConfig::{for_table, apply_filters}`. It covers the field types used by these examples, not the separate `usePowerSearchConfig` checklist.
- **16–17, 19:** The sheet trigger displays committed (not draft) tokens, and closing the manager or Add sheet returns focus to the respective opener. The explicit popover example has its own controlled filters; it is distinct from the adaptive, prepopulated PowerSearch showcase.

## Verification only / pending coordinator checks

- **01–04, 11–12, 15–17, 20–22, 24:** The saved configured field already had the default compact-touch policy, initial combobox hydration, field states and slots, controlled operations, label/free-text support, handle and host attribute targeting, staged sheet edits, and the four named field examples. These were inspected rather than reimplemented. Runtime parity and browser accessibility remain to be verified.
- Added SSR and table-filtering coverage in `tests/power_search.rs` and table/draft coverage in `tests/power_search.browser.mjs`. The coordinator owns the CSS bundle, Rust checks, WASM build, and browser runs. The checklist remains open.

## Blocked or still open

- `src/lib.rs`: re-export `PowerSearchDateRange`, `PowerSearchDateRangePreset`, `PowerSearchRangePart`, and `PowerSearchRelativeUnit` from `power_search` so callers can name custom range and interval preset types. The generated date field and built-in relative presets do not need callers to name those types.
- `src/tokenizer/with_options.rs`: the shared Tokenizer has no separate list-value sheet. PowerSearch keeps list editing in its value step rather than implementing a second Tokenizer owner.
- `src/calendar/component.rs` and `src/calendar/range_calendar.rs`: picker grids remain Gregorian; only browser token date labels use the provider calendar. Zone-aware date editing is browser WASM only.
- `src/theme/component.rs`: the stylesheet-backed Theme does not supply upstream width-breakpoint adaptations. Adaptive uses the pinned default viewport and pointer query. Live focus handoff across a presentation change, async/partial suggestion sources, upstream search ranking, and rebasing a draft over external filter updates remain open.
- `assets/astryx.css`: coordinator regeneration is required for the overflow layout.
