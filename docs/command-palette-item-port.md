# CommandPaletteItem coordinator checkpoint

## Verified public acceptance

Contribution [#527](https://github.com/yuenshingyan/astryx-dioxus/pull/527) and
separate ledger [#528](https://github.com/yuenshingyan/astryx-dioxus/pull/528)
passed both independent publication gates. Main contains the approved optional-state
API, context inheritance, callbacks, scrolling, press feedback and both named recipes.
All six exact detail IDs are checked. Inventory is 220/261, with 41 outside integration.
The full Item/parent checkbox remains open.

The [public proof](command-palette-item-integration.json) records 18 executed checks,
1,896 Rust/doc tests and 53 bounded browser suites. Both exact-head CI events passed
on their first attempts for each PR. Trees, confirmed merges, fetched-main ancestry
and source hashes passed validation. No reports, results, archives or holds changed.

This coordinator runtime intentionally retains its private ancestry. The following
section describes its old runtime and saved evidence, not the current public API.
See the [publication record](prerequisite-implementation/CommandPaletteItem-publication.json)
for the distinction. Physical devices, speech, hydration, independent executed React
paint and full parent/theme/StyleX/ref equivalence remain open.

## Historical runtime checkpoint

Compared the pinned Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e` `CommandPaletteItem.tsx`, its English API documentation, `CommandPaletteContext.ts`, the parent item renderer, and both `CommandPaletteItem` catalog templates and implementations. The checklist remains open.

## Implemented

- **01 (documentation):** Documented all three `false` defaults and the distinction between highlight and picker selection. The item API also documents unique values, presentational children, and who owns keyboard selection.
- **05:** Named the existing manual composition **CommandPaletteItem — Basic**. It shows the four pinned rows, including highlighted Open Recent and disabled Publish.

## Existing behavior / verification only

- **01 (standalone defaults), 02:** SSR covers the emitted option semantics, value, explicit independent states, and omitted defaults. Values must be unique within the list; callers supply non-interactive children.
- **02–03 (pointer and standalone):** The item browser regression checks the Basic heading and rows, standalone tab indices, real pointer activation by value, suppression with a handler supplied on the disabled row, and the disabled option in the accessibility tree. The existing standalone shortcut rows still exercise presentational key hints and selection without highlight; they are not the named inline showcase.
- **03–04 (local palette):** The existing parent browser test covers query focus, listbox ownership and `aria-activedescendant`, arrow movement, and Enter reaching the local parent's `on_select` prop. The local item has no independent keyboard model. That legacy parent callback is not the source-backed `on_value_change` API.

## Blocked

- **01 (context-derived state):** The current local parent passes highlight explicitly and has no picker value. The item uses public `bool` fields in `CommandPaletteItemProps`; changing them to optional booleans to distinguish omission from explicit `false` requires approval for the public API change.
- **03 (`on_value_change`), 06 (inline `render_item` showcase):** The saved source-backed parent at `0109c0f` has the parent callback and rendering hook, but is not integrated. Its reusable API requires changes outside this assignment: `src/lib.rs`, `src/typeahead/base_typeahead.rs`, `src/typeahead/base_typeahead/search.rs`, `src/typeahead/mod.rs`, and `src/typeahead/types.rs`. The saved parent still passes item state explicitly; its integration would not by itself complete **01**.

Rust tests/builds, browser execution, and bundle generation were deferred to the coordinator. Manual screen-reader checks (announcements of active, chosen, and disabled options) and visual comparison of row states against upstream remain open; the inline example needs those checks after integration.
