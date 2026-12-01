# useTableColumnSettingsState

## Source and implementation

Pinned Astryx source: `476a3153417dbf75c565f7df05b0784e94ddd59e`. Reviewed the [state hook](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/plugins/columnSettings/useTableColumnSettingsState.tsx), [its tests](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/plugins/columnSettings/useTableColumnSettingsState.test.tsx), [the companion transform](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Table/plugins/columnSettings/useTableColumnSettings.tsx), and the [Column Visibility Picker](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Table/useTableColumnSettingsStateHookUsage.tsx).

- **01, 05:** `UseTableColumnSettingsStateConfig` takes ordered caller-owned keys, a change callback, and metadata (key, label, optional group and always-visible flag). The state handle exposes read-only keys and the unchanged configuration for `use_table_column_settings`. It renders nothing and owns no styles or variants.
- **02, 03, 04:** Toggle removes an active key or appends an inactive one; always-visible toggles do nothing. Queries read the current render's inputs. Show all uses metadata order. Reset uses the supplied defaults as-is, even when empty, or shows all when omitted. The list setter keeps first occurrences in input order and appends missing always-visible keys in metadata order. Commands emit requests, not local mutations.
- The existing Rust plugin helpers keep their own normalization policy (e.g. filtering unknown picker values and adding essential keys on reset). The new state helper follows the pinned state commands instead: the list setter keeps supplied strings and reset doesn't repair the caller's defaults. Callers should use configured keys for individual toggles and include essential keys in their controlled selection and defaults.
- **useTableColumnSettingsState — Column Visibility Picker** is registered in the existing Table showcase. The demo uses the pinned team data and a `Columns` popover with controlled checkboxes, non-toggleable `Name`, and a `Reset` button.

## Verification-only items

- `tests/use_table_column_settings_state.rs` covers metadata and config pass-through, composition with the existing transform, caller-controlled rerenders, toggle ordering and essential no-op, show all, explicit/empty/omitted resets, and setter order, deduplication and essential-key enforcement.
- `tests/use_table_column_settings_state.browser.mjs` exercises Enter activation of the Columns and Reset buttons, accessible checkbox and dialog names, essential-column protection, keyboard toggling, matching header/cell order, and Escape dismissal with focus return. The initial coordinator run stopped at popover opening: the CDP key event omitted Enter's character, needed for native button activation. The repaired browser test is pending a coordinator rerun.
- Manual comparison with the pinned picker (popover spacing, widths, and alignment) and assistive-technology review remain open. The headless API itself has no visual states to compare.

## Blocked items

None. The checklist remains open pending verification.
