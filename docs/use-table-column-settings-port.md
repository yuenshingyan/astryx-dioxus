# useTableColumnSettings port

Source: Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e), specifically `packages/core/src/Table/plugins/columnSettings/useTableColumnSettings.tsx`, its tests, the sibling state implementation, and `packages/core/src/Table/useTableColumnSettings.doc.mjs`.

## Implementation

- **01:** `use_table_column_settings` takes column metadata and a controlled list of visible keys in display order. Commands report requested keys via the callback and do not change the current settings until the caller supplies new keys.
- **02:** Toggle removes a visible toggleable column or appends a hidden one. Set accepts an ordered picker or reorder request, preserving essentials. Optional group names are exposed to custom pickers.
- **03:** Reset requests the supplied defaults in order, or every column in definition order if omitted. Like other picker requests, it ignores unknown/duplicate keys and appends missing essential keys. The transform itself honors the controlled order without inserting essentials; callers should include them in the controlled list.
- **04:** The headless column transform takes a keyed slice, so callers can share the filtered order between native `Table` headers and body cells without a new data model. `multi_selector_options()` supplies labeled, disabled-aware `SelectorChoice`s. The hook renders nothing and owns no style variants.

The pinned implementation is a pure Table column transform; the toggle and reset operations are in its companion state hook, and the template maps options inline. This port exposes the checklist's requested operations on the controlled column settings handle, without adding the separately assigned `useTableColumnSettingsState` API.

**Table — Column Settings** (`TableColumnSettingsTable.tsx`) is registered in the Table showcase. It uses the pinned team data, toolbar, initially selected columns, essential Name option, row hover, and relative width weights. The separate **Column Visibility Picker** template is associated with `useTableColumnSettingsState`, not this hook.

## Verification only

- `tests/use_table_column_settings.rs`: controlled order and callback requests, invalid/duplicate keys, toggle guards and order, explicit and omitted defaults, grouping metadata, and labeled/disabled options.
- `tests/use_table_column_settings.browser.mjs`: native MultiSelector DOM and accessible name, hide and re-show with append order, matching table headers/body, and essential Name retained even when omitted from a picker update.
- Closure regression assertions additionally cover updated owner inputs for toggle/reset, invalid and duplicate defaults, ignored unknown toggles, deduplicated metadata, and empty SSR output with no initial callback. See `docs/closure-evidence/useTableColumnSettings-closure-01.json` for the requirement-to-assertion mapping.
- Recovery review: `docs/queue-recovery.md` and saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` were inspected. The saved tip changes the Stack Toast verifier, not this hook; its column-settings Rust suite matches the starting worktree. Existing production behavior was retained.
- The Rust and browser tests are delegated to the coordinator and have not been run for this closure. Only `git diff --check` and browser-suite JavaScript syntax checking were run locally. No Cargo command, browser, service, manual device check, or spoken-output check was run.
- Requirements 01–04 concern a headless API with no standalone appearance variants. Empty SSR and browser DOM assertions are behavioral evidence, not visual parity evidence. No pinned appearance comparison is claimed; the toolbar/picker appearance limitation below remains outside this hook-only closure.

## Blocked parity

The existing native `MultiSelector` displays its label and accepts only flat options. Exact parity with the upstream hidden-label picker and rendering group headings in that picker would require changes outside this assignment in `src/multi_selector/component.rs` (and to the picker option API for groups). Group metadata remains available to custom pickers; the pinned named template itself is ungrouped.
