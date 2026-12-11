# Typeahead

Compared with Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Typeahead.tsx`, `Typeahead.doc.mjs`, `BaseTypeahead.tsx`, `types.ts`, and the five `packages/cli/assets/templates/blocks/components/Typeahead` templates.

`Typeahead` retains the original local-options API, including its publicly constructible props and `BaseTypeaheadOption` shape. `TypeaheadWithOptions` exposes the additional field, result, source and menu props. Both keep the selected item caller-controlled, including when a clear is declined. The exported standalone `BaseTypeahead` and `TypeaheadItem` are unchanged. The request state is private to the BaseTypeahead module; the field reuses Field, InputGroup's input context, Token, the clear action, the shared tooltip/announcement bridges, and Spinner.

- A custom source can return `Ready` or `Pending` and publish interim results via its per-request context. New lists append previously unseen IDs in order up to the menu cap. Closing or superseding the request cancels the component task and invalidates its publisher. The source owns external operations and any independent cancellation they need.
- Custom listbox renderers receive the listbox and can wrap it. To make an action arrow-accessible, supply it as a result and handle its `on_change` request, rather than putting a separately focusable control inside an option. A rich empty message can contain a separate link or button. The shared polite announcer reads rendered text and omits `aria-hidden` content.
- `handle_ref` is an optional caller-owned signal slot for internal open/close commands. A dialog render can request close with its callback; a listbox-to-dialog transition can request reopen from `on_change` without a controlled open prop.
- The five named examples were already present (13–17). The four 320px examples now use `Center` as in the pinned templates. The Fruit helper and caller-controlled clear demonstration are retained, and a separate menu-controls example exercises the listbox-to-dialog handoff.

## Checklist follow-up

- **Implementation (05, 07–08, 10–12):** Clearing the draft to blank restores focus suggestions when enabled; a blank field with focus suggestions off does not bootstrap. The enabled selected token is the field's tab stop. Activating it searches the selected label and selects the draft text; Escape first closes the list, then restores the token. The disabled combobox remains the tab stop even with a selection. A stationary pointer no longer overrides the result highlight. Dialog dismissal restores the opener or the field's current visible focus target. InputGroup participation is marked on the control only.
- **Verification only (01–04, 06, 09, 13; visual and browser verification also open for all changed items):** The existing controlled value, field props, disabled description and guards, incremental source updates, and DOM-text announcements were not reimplemented. Check them in the browser, including hidden versus empty rendered text and late partial/final updates. `tests/typeahead.rs` adds markup assertions and `tests/typeahead.browser.mjs` adds token, bootstrap, cap, empty state, and dialog-focus regression cases. Focused rustfmt, JavaScript syntax and diff whitespace checks passed. Browser, Cargo, Clippy, SSR and visual checks were not run in this worktree; the checklist remains open. The coordinator regenerates `assets/astryx.css`.

## Typeahead-closure-17 — With Validation

- Re-read the pinned `TypeaheadWithValidation.doc.mjs` and `.tsx` at
  `476a3153417dbf75c565f7df05b0784e94ddd59e`. The existing Office example already
  matches the recipe's label, placeholder, eight office labels, 320px Center,
  and error message (`Please select an office location`). No production change
  was needed.
- `validation_recipe_renders_inline_error_describing_office_combobox` in
  `typeahead_closure` asserts the inline error, one exact message, invalid
  combobox, default status ID target, and absence of tooltip presentation.
  The focused executable `typeahead_closure` browser suite checks the actual Office
  recipe's visible inline message and description association before filtering,
  while London is offered, after keyboard selection, and after clearing. These
  are semantic/interaction assertions, not visual comparisons.
- Reviewed `docs/queue-recovery.md` and saved Git result
  `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: that result changes Stack Toast queue
  verification only and contains no Typeahead work to recover.
- **BLOCKED visual closure:** no pinned With Validation reference capture with
  reproducible viewport, theme, fonts, and state metadata is available. Supply
  that capture (or a reproducible pinned upstream rendering fixture) before
  adding an actual Rust-output raster comparison. DOM visibility does not prove
  appearance parity. No visual comparison, manual device check, or spoken-output
  check is claimed.
- Integration repair: the coordinator's Rust run exposed callback construction
  outside a Dioxus runtime. The closure test now creates its RSX in a
  `VirtualDom::new` root, rebuilds it, and renders that DOM, matching the existing
  runtime-aware SSR pattern in `tests/typeahead.rs`. All assertions are retained;
  production code is unchanged. The coordinator's subsequent Rust run passed.
- Local validation: focused rustfmt, JavaScript syntax, evidence JSON parsing,
  and Git whitespace checks passed. Cargo and
  Chrome were deliberately not run; the coordinator must execute `typeahead_closure`
  (Rust and browser) on the combined commit.
- Browser integration repair: the declared broad `typeahead` suite failed at its
  existing Fruit token Enter/selection-range wait, before reaching the Office
  checks. Moved only the Office assertions into `typeahead_closure.browser.mjs`
  and declared that focused executable suite. It independently navigates, waits
  for Office and document focus, then checks the same initial/filter/select/clear
  states. The unrelated Fruit regression is neither changed nor claimed fixed;
  no retries or production changes were added. Browser execution is still
  deferred to the coordinator as requested.

## Blocked parity and renderer limits

The popup is still field-anchored and inline, not a Layer-hosted surface. Overflow clipping and viewport placement parity require an anchor-only shared layer presenter; `src/layer/use_layer.rs` currently provides placement names, and the external-trigger Popover (`src/popover/component.rs`, `src/popover/popover.js`) targets a button rather than a combobox-owned menu. Those files are outside this assignment. Browser timing, dismissal, focus and scroll use the document-eval bridge; renderers without that bridge have no fallback. Contiguous result groups are labeled without reordering rows already shown.
