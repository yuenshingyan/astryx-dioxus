# useMultiCombobox queue follow-up

Reviewed Astryx revision `476a3153417dbf75c565f7df05b0784e94ddd59e`:
`packages/core/src/MultiSelector/hooks.ts`, `useMultiCombobox.doc.mjs`, the
shared typeahead, RTL and highlight-scroll hooks, and the
`MultiSelector/useMultiComboboxHookUsage` CLI template. The saved rich
MultiSelector commit (`2381ce6a`) has popup-local navigation, not the public
hook. The saved Issue Labels example (`502fb234`, already on the queue base)
had a private, search-only implementation. This follow-up retains its UI,
filtering, selection and focus restoration and replaces only the duplicated
navigation and popup bindings. The native `MultiSelector` is unchanged.

## Implemented

- **:01–04** — Headless `use_multi_combobox`, owned by `src/multi_selector/`
  with a crate-root export. Callers own visibility, rendered row order, and
  selection. Opening may be refused without changing the highlight; hook
  dismissal clears the index and the typed prefix before calling `on_close`.
  Optional modes default to off; grid actions have an independent cell and
  can be activated without selecting the row.
- **:05–10** — Enabled-edge opening, disabled-row skipping, key navigation,
  nonsearch prefix cycling and clearing, and search-safe editing. Grid arrows
  use the focused control's computed direction in browser WASM. Search callers
  can keep Home/End for the caret and forward PageUp/PageDown for navigation.
- **:11–13** — Pointer highlight does not scroll or change focus; keyboard
  row changes can scroll the active option into view. The caller renders IDs,
  roles, and `aria-activedescendant`; the latter is absent when closed or
  unhighlighted. The named **useMultiCombobox — Issue Labels** example uses
  `use_announce` for changed queries and retains its open, multiselect popup.
  **Column Details** demonstrates action cells and a disabled selection cell
  whose action is still available.

## Verification only

- `tests/use_multi_combobox.rs` exercises default and disabled modes, opening
  refusal, reset on closing, enabled-edge navigation, keyboard clearing,
  typeahead activation, grid action isolation and index-driven cell reset.
  The headless render assertion checks that the hook adds no ARIA markup to
  an unwired caller. Colocated unit tests cover prefix refinement, cycling,
  expiry and disabled-edge lookup.
- `tests/use_multi_combobox.browser.mjs` exercises real search edits, caret
  keys, paging and result announcements; LTR/RTL grid arrows, action and
  option IDs, focus retention, keyboard scrolling versus pointer highlight,
  Tab dismissal and closed clearing. `tests/multi_selector.browser.mjs`
  checks Issue Labels option clicks and native Enter/Space token removal,
  including focus restoration and preserving the query when the last token
  is removed. Chromium needs the Enter character in the CDP key dispatch to
  activate the native remove button.
- The coordinator should run the Rust tests, the showcase WASM build and both
  browser suites. No Rust build or browser was started here. Manual checks
  remain open for spoken result counts and action/selection feedback with
  assistive technology, real pointer behavior across engines, and visual
  comparison of Issue Labels with the pinned example.

## Scope limits and blocked items

No assigned checklist item requires an out-of-scope file. This is not a claim
of full upstream parity: the Rust prefix matcher is case-insensitive, not the
upstream accent/stroked-letter matcher; the examples use pointer movement to
avoid treating a stationary pointer over a scrolling row as a hover. The
separate rich MultiSelector integration remains out of scope. The checklist
stays open.
