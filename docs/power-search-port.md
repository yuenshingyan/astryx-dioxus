# Power Search: typed filter checkpoint

`src/power_search/` builds caller-owned filter clauses from configured fields and operators. This checkpoint supports text and enumeration values, prevents duplicate additions, and renders committed clauses as removable Tokens. The component emits changes; it does not execute a search.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `PowerSearch/PowerSearch.tsx` (`580c801f6a8196f7f9ac95ca1eb5b61ad9ed62c7`), its spec (`bc581d6020060700658b26809450c927aff30a3c`), and the showcase (`7737940ccae19881bb3cd245100d17c0f7d06282`). The adapted showcase retains the Status and Title filters but uses native controls in place of the upstream tokenized editor.

The original checkpoint passed the CSS bundle check, five Rust checks, and four Chrome suites. The focused suite checked the group name, duplicate prevention, text and enumeration additions, and removal using dispatched events.

## Configured field

`PowerSearchWithConfig` adds the required config and ordered change events without replacing the original `PowerSearch` props or its text/enum filter structs. The filter list is controlled; use `on_change` to store each event's `filters`. A sheet edits a private draft and publishes the operation snapshots at Done. A clear-all operation reports the first removed index and leaves locked clauses intact. If the caller replaces the controlled filters while a draft is open, the draft is not applied against the changed array.

Compared with pinned `PowerSearch.tsx`, `PowerSearchBottomSheet.tsx`, `types.ts`, `PowerSearchEditPopover.tsx`, `PowerSearchValueEditor.tsx`, and `useAdaptivePresentation.ts`. In the pinned source `menuWidth` goes to the main `Tokenizer` search popup, `maxSearchResults` limits nonblank main searches, and `maxOperatorMenuItems` goes through `maxMenuItems` to string/entity value suggestions, not the selector of operators. The port uses one prop for each. Adaptive uses the pinned default compact width/height and coarse-pointer query; theme-specific breakpoint overrides are not implemented. SSR and hydration start with the combobox.

The showcase includes the pinned Content Search, Full Featured (local fixture), Preset Filters, and PowerSearch examples. The latter explicitly chooses `Popover`. Other configured editors include no-value, integer/float, time, string list and custom serialized value. Results are caller data; this component does not execute searches against an application or service. `content_search_field_key` routes free text to a field's default string operator.

## Still open

- Theme-adjusted compact breakpoints, focus handoff during a live presentation change, keyboard/touch and visual checks, and full upstream focus restoration and draft rebasing.
- `unfocusedInline` and `unfocusedLayer` token overflow (and the corresponding sheet warning), plus upstream query ranking and async suggestions.
- String/entity regex paste tokenization and sorting, and forwarding the configurable value-suggestion cap into string-list Tokenizer. The repository's Tokenizer currently has no separate adaptive sheet for lists.
- `nested`, all date editors, range part and preset shapes, relative permissions, IANA time-zone/calendar handling, and their Unix-second storage rules.
- Generated configuration/table filtering, `PowerSearchSearchWithTable`, and `usePowerSearchConfigHookUsage`. The separate hook checklist is not part of this contribution.

The configured field was not built or browser-tested in this pass. The component checklist remains open.
