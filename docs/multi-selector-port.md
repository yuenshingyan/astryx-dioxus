# Multi Selector: native listbox checkpoint

The Issue Labels example now uses the public hook; see the
[useMultiCombobox follow-up](use-multi-combobox-port.md) for its separate status.
The agent-08 notes below describe the earlier checkpoint.

## MultiSelector-closure-01 audit (agent-08)

**BLOCKED; no requirement closed.** The current `MultiSelector` is still the
native multiple select in `component.rs`; it has none of the size, variant,
trigger-display, indicator-position, or surface-presentation props assigned here.
No production code or tests were changed to simulate those missing contracts.

Reviewed Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: its own
patch changes only Stack Toast queue-verification scripts, not MultiSelector.
Its MultiSelector tree matches the current assigned implementation (including
the native browser suite and showcase). Reviewed `docs/queue-recovery.md` and
the saved rich implementation at `2381ce6afcfa68722da829eb782728f1a8a61a3c`
before considering recovery; that implementation is not integrated here.

Fetched and reviewed `packages/core/src/MultiSelector/MultiSelector.tsx` and
`MultiSelector.doc.mjs` from `meta/astryx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The relevant contracts are:

- **MultiSelector:01:** upstream `useSize(sizeProp, 'md')`, `sizeStyles`
  sm/md/lg, and input/secondary/ghost trigger styles. The native port has no
  corresponding trigger or props.
- **MultiSelector:02:** upstream `renderTriggerContent` defaults to count;
  `formatValue` runs only for nonempty count/labels; badges default to three
  before +N. Labels also truncate after three. Saved `trigger_display_element` has the
  badges-before-formatter branch but joins all labels without upstream's
  three-label overflow; recovery alone is not proof of full fidelity.
- **MultiSelector:03:** upstream `renderItem` places the checkbox before or
  after the content for both ordinary and select-all rows. The native port
  has neither custom checkboxes nor a select-all row.
- **MultiSelector:04:** upstream delegates popover/bottom-sheet/adaptive to
  `useSelectorPresentation`; adaptive means compact coarse-pointer screens.
  A permanently visible native listbox does not implement any of these.

Prerequisite: coordinator integration (or explicit expanded edit permission) for
`src/lib.rs` public rich exports, `assets/styles/components/multi-selector.css`,
`assets/styles/order.txt`, and coordinator regeneration of `assets/astryx.css`,
together with the saved component/showcase files. Preserve the native component
API and Issue Labels coverage. Do not recover the entire commit blindly: it also
changes the checklist and README, outside this assignment.

Pinned appearance additionally requires reproducible executed upstream reference
captures for the assigned trigger/surface states, with pin, theme, fonts,
viewport, DPR and pointer metadata, plus a matching port/reference raster
comparison test. No such MultiSelector captures or comparison were available in
the inspected tree; DOM assertions cannot substitute for that comparison.

Existing executable `tests/multi_selector.browser.mjs` asserts native `multiple`
and missing-value validity, accessible Columns labeling, rollback to Name/Role,
repeated FormData values, and loading/focus preservation. Its Issue Labels
assertions exercise the separate combobox hook, not the missing rich selector.
None asserts :01–04. Adding assertions against nonexistent rich APIs or DOM
would only introduce known-failing tests, not verify these requirements.
No Cargo or Chrome execution, services, manual device checks, spoken-output
checks, or visual comparisons were performed for this assignment. Coordinator
must run the declared suite after integration and add focused rich-state tests.

## agent-08 checklist follow-up

Reviewed the pinned `MultiSelector.tsx`, `MultiSelector.doc.mjs`, `hooks.ts`, and
CLI templates at `476a3153417dbf75c565f7df05b0784e94ddd59e`. The queue base
only exposes the native listbox; the separate saved commit
`2381ce6afcfa68722da829eb782728f1a8a61a3c` already contains a rich popup and the
seven rich examples. Do not reimplement those examples against the native
listbox or replace its public API to make the popup fit.

### Implemented

- **MultiSelector:25** — `useMultiCombobox — Issue Labels` reuses the saved
  example-local hook with existing Card, Item, and Token components. The input
  owns focus and points to the highlighted option; Enter and mouse clicks
  toggle membership without closing. Removing a token returns focus to the
  input. This example does not expose the separately tracked public hook API.

### Verification only

- The scoped browser suite retains native label, required, loading, rollback,
  and form serialization coverage. New assertions cover Issue Labels keyboard
  navigation, filtering, Enter, pointer selection, and token-removal focus.
- Once integrated, reuse the saved implementation for **:01–04, :06–07,
  :10, :12, :15, and :18–24** and verify the public behavior before marking
  anything complete. These items are present by inspection of the saved code,
  not verified on this queue base.
- No browser or Rust build was run for the queue follow-up. The checklist
  remains open.

### Blocked

- **MultiSelector:01–24** — Integrating the saved rich popup and examples needs
  `src/lib.rs` (public exports), `assets/styles/components/multi-selector.css`
  (component paint and layout), and `assets/styles/order.txt` (cascade entry).
  The coordinator must also regenerate `assets/astryx.css`. These files were
  not edited. When bringing in the saved work, retain the standalone Issue
  Labels example and its regression coverage from this follow-up.
- The saved branch still needs follow-up after integration: **:05** uses InfoTip
  instead of the disclosure-replacing status glyph; **:08–09** need a disabled
  precedence/form check (pinned upstream omits disabled hidden inputs, while the
  saved work renders them); **:11** needs a stable grid role and action access
  on disabled choices; **:13–14** need live-region, loading, and create event
  verification (the saved code also suppresses creation for an already selected
  value, beyond upstream's label check); **:16** needs focus and visibility
  callback coverage, including the disabled key path; **:17** needs grouped and
  horizontal layout verification for container overrides and single-line values.

## Earlier native verification

`src/multi_selector/` composes Field with a native multiple select. The caller owns selection; retained choices keep their callback order, and new choices are appended. Native form data submits repeated values in option order. The control reconciles to the caller's selection after a change, including when the caller declines it.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `MultiSelector/MultiSelector.tsx` (`eb891dd212e4c04947a41595e7b230bf9a5384ba`), its spec (`9a61b54f8a1d81bada344c65aff24ff35515f97e`), and the Columns showcase (`0e959329f9e61c181c424d759bd19c328727b620`). The adapted showcase retains the five column choices and uses a visible native listbox rather than the custom popup. It declines Created to demonstrate rollback.

The CSS bundle check, all five Rust checks, and four Chrome suites passed. The focused suite verified native labeling, required validation, selection order, rollback, and repeated form values using dispatched change events. The validation follow-up adds a description and caller-owned attached or detached status messages via Field. In the Columns showcase, rejecting Created preserves the committed selection and exposes the error in the listbox’s accessible description without changing native validity. Chrome verified that accepting another selection removes the error and keeps the help text. The CSS bundle check, all five Rust checks, and the MultiSelector, Selector, FieldStatus, and showcase-navigation Chrome suites passed. The loading follow-up adds caller-controlled `is_loading`. The native listbox exposes `aria-busy` and shows a decorative spinner without disabling the supplied options. Chrome verified preserved focus and form values when loading starts, continued selection through a dispatched change event, and removal of the busy state. The CSS bundle check, all five Rust checks, and the MultiSelector, Selector, FieldStatus, and showcase-navigation Chrome suites passed. Native keyboard selection, touch interaction, Spinner motion, and spoken feedback were not tested. The custom popup, rich options, search, tokens, select-all, and visual parity remain open. The checklist remains open.
