# Base Typeahead: local search checkpoint

`src/typeahead/base_typeahead.rs` provides a single-selection combobox with a caller-owned selection and a local query. The results use the existing TypeaheadItem presentation. Arrow keys move the active option without moving DOM focus out of the input. Enter commits the active result; Escape dismisses the list. On blur, uncommitted text gives way to the selected label.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Typeahead/BaseTypeahead.tsx` (`7e49d504d09187ec5cc9f519de745b9fa5aaaa06`), its spec (`a106e433d826d0e25ea6012e48c285f670bd76cc`), and the frameworks showcase (`6a5efcbd8fa86fb7a95126acce02072e62fe293b`). The adapted showcase retains the three frameworks and their categories, using built-in result rows instead of custom rendering.

The original checkpoint reported passing stylesheet, Rust and Chrome suites. Those are historical results, not verification of this closure assignment. The checklist remains open.

## BaseTypeahead-closure-01 audit

Reviewed the saved queue record at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, `docs/queue-recovery.md`, the saved implementation `bd6c7c10` and its repairs `bdcd8ee5` / `bad88835`, and the terminated closure record `cc6ad6d1`. The saved queue result failed compiling `tests/base_typeahead.rs` with E0034; it is not a verified implementation to restore wholesale. The current branch still has the local-search checkpoint, not that bare-engine patch. The pinned `packages/core/src/Typeahead/BaseTypeahead.tsx` was fetched directly from commit `476a3153417dbf75c565f7df05b0784e94ddd59e` and inspected for the bare-input, size, menu and imperative-open contracts.

### Existing behavior covered, not reimplemented

- `tests/base_typeahead_closure.rs`: `named_combobox_has_linked_default_listbox_and_no_selected_token` checks the supplied input ID/name/descriptions/invalid state, initial collapsed state, a resolving default-listbox reference, and absence of selected-token and clear-button markup. `null_selection_renders_an_empty_named_input` checks nullable selection and absence of a collapsed active descendant. Both render through a `VirtualDom`, rather than the failed saved test's standalone element path.
- `tests/base_typeahead_closure.browser.mjs`: the added Caller-owned selection fixture declines `on_change`. Assertions require the `next` request while the caller keeps `react`, arrow navigation retaining input focus, restoration of the caller's label on blur, and an external clear to `None` without another selection request. `tests/base_typeahead.browser.mjs` remains the existing executable bootstrap/filter/selection/dismissal suite.

### BLOCKED prerequisites; no production engine or CSS changes

- **01:** Current BaseTypeahead renders a wrapper and owns border/focus CSS. Removing that wrapper/chrome and selected-label display changes the public rendering contract. Approval is required before that breaking change. Scope must also include `src/power_search/value_editor.rs` (which relies on the selected label and chrome) and `src/tokenizer/component.rs` (which needs caller-owned chrome/anchoring); neither is permitted in this assignment. The saved patch itself records these caller migrations as unresolved. No selected-value token already exists, but that alone does not satisfy 01.
- **02:** `Option<BaseTypeaheadOption>` is caller-controlled, as the new tests exercise; arbitrary `T`, size-dependent result padding, query notifications and open notifications are absent. Approval of the generic/additive typed API and permission to update its public re-exports in `src/lib.rs` are needed. Do not count TypeaheadWithOptions's size/notification implementation as standalone BaseTypeahead evidence.
- **03–04:** Standalone BaseTypeahead has only a default listbox and internal visibility. It has no custom menu prop, dialog renderer, handle slot or visibility callback. These features exist on TypeaheadWithOptions only. Restoring the saved bare-engine integration is deferred with the public-contract/caller-migration decision above; neither dialog focus-taking nor the selection-to-dialog handoff is verified for BaseTypeahead.
- **Pinned appearance:** No reproducible upstream BaseTypeahead reference capture and output-comparison fixture is available here. Closure needs pinned captures with viewport/theme/font/state metadata and an executable raster comparison against the Rust output. DOM/SSR assertions above are explicitly not visual-parity evidence. No manual device or spoken-output claim is made.

Local checks: focused rustfmt, JavaScript syntax, JSON parsing and diff whitespace only. Cargo, Chrome and visual comparisons were not run, as instructed; the coordinator must run the declared suites. The generated stylesheet was not edited.
