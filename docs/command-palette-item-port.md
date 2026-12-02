# CommandPaletteItem checkpoint

Compared the pinned Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e` `CommandPaletteItem.tsx`, its English API documentation, `CommandPaletteContext.ts`, the parent item renderer, and both `CommandPaletteItem` catalog templates and implementations. The checklist remains open.

## Implemented

- **01 (documentation):** Documented all three `false` defaults and the distinction between highlight and picker selection. The item API also documents unique values, presentational children, and who owns keyboard selection.
- **05:** Named the existing manual composition **CommandPaletteItem — Basic**. It shows the four pinned rows, including highlighted Open Recent and disabled Publish.

## Existing behavior / verification only

- **01 (standalone defaults), 02:** SSR asserts option semantics, identity, explicit states, and omitted defaults. `option_preserves_presentational_content_under_its_value` asserts a decorative icon, label, description, and key hint without controls. Values must be unique within the list and children must be non-interactive; these are caller contracts.
- **02–03 (pointer and standalone):** The item browser regression asserts standalone tab indices, real pointer activation by value, suppression with a handler supplied on the disabled row, and the disabled option in the accessibility tree. Standalone ArrowUp, ArrowDown, Enter, and Space must leave the reported value and option state unchanged. The shortcut rows are not the named inline showcase.
- **03–04 (local palette):** The parent browser suite asserts that the query retains focus, `aria-controls` resolves to the listbox, and `aria-activedescendant` points to the uniquely identified, highlighted option. Both arrow directions move highlight without setting selection. Nested controls are absent. The output is unchanged before Enter and then reports the active value through the legacy parent `on_select`; this does not verify the upstream `on_value_change` API.

## Blocked

- **01 (context-derived state):** The current local parent passes highlight explicitly and has no picker value. The item uses public `bool` fields in `CommandPaletteItemProps`; changing them to optional booleans to distinguish omission from explicit `false` requires approval for the public API change.
- **03 (`on_value_change`), 06 (inline `render_item` showcase):** The saved source-backed parent at `0109c0f` has the parent callback and rendering hook, but is not integrated. Its reusable API requires changes outside this assignment: `src/lib.rs`, `src/typeahead/base_typeahead.rs`, `src/typeahead/base_typeahead/search.rs`, `src/typeahead/mod.rs`, and `src/typeahead/types.rs`. The saved parent still passes item state explicitly; its integration would not by itself complete **01**.

Rust tests/builds, browser execution, and bundle generation were deferred to the coordinator. Manual screen-reader checks (announcements of active, chosen, and disabled options) and visual comparison of row states against upstream remain open; the inline example needs those checks after integration.
