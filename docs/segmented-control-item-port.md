# Segmented Control Item checklist follow-up

Source compared at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: [item implementation](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/SegmentedControl/SegmentedControlItem.tsx), [item API](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/SegmentedControl/SegmentedControlItem.doc.mjs), and [the two item templates](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/SegmentedControlItem). See the [group port notes](segmented-control-port.md) for group behavior and remaining group differences.

## Implemented (05–06)

- `SegmentedControlItemBasic` (**SegmentedControlItem — Basic**) shows Board, List, and Timeline as label-only choices, initially on Board.
- `SegmentedControlItemShowcase` (**SegmentedControlItem**) centers the same choices with their named icons and adds a disabled Chart option. Each example owns a separate controlled value and uses the existing item API. A separate example starts with a disabled selection so its Tab behavior can be exercised without changing either pinned template.

## Verification only (01–04)

No component or CSS changes were needed for these rows. The item already requires `value` and `label`, derives its checked radio state from the group, and renders a visible label or uses that label as `aria-label` when hidden. An optional decorative icon precedes the text. The selected segment retains `tabindex="0"` even when individually disabled; it uses `aria-disabled`, not the native `disabled` attribute, and activation is guarded. The parent sets the `sm`/`md`/`lg` size and Hug/Fill layout; the item has no independent variants. Existing group tests cover the parent size attributes and Hug/Fill geometry.

## Closure assignment SegmentedControlItem-closure-01 (01–04)

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md` before extending tests. The saved item implementation,
examples, and browser coverage were already present; no production code or CSS
needed changing. Re-read the pinned item implementation, item API, and group
context at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

- **01:** The Rust item signature requires `value` and `label` and has no selected
  boolean. `controlled_group_renders_one_checked_radio_and_preserves_content_names`
  asserts radio/group roles, one checked item and one Tab stop. The item browser
  suite asserts that clicking List updates only its owning group's checked radio
  and Tab stop, leaving the other group's Board selection unchanged.
- **02:** New SSR test
  `visible_and_hidden_labels_preserve_names_and_optional_icon_order` covers all
  four label/icon combinations: default visible text, omitted optional icon,
  icon-before-label order, decorative icon hiding, and hidden labels supplied as
  `aria-label` without a visible label span. Existing browser AX assertions compare
  computed radio names to `Timeline` and `Grid`.
- **03:** That new SSR test also asserts default-enabled attributes are absent.
  `individually_disabled_selected_item_still_renders_as_the_tab_stop` asserts the
  disabled selected Chart radio keeps `tabindex=0` without native `disabled`.
  The existing browser suite checks blocked disabled activation, real Tab entry
  to Chart, and End moving selection/focus to enabled List.
- **04:** New SSR test
  `parent_size_and_layout_matrix_keeps_the_same_controlled_item_contract` checks
  all six sm/md/lg × Hug/Fill combinations: only the group publishes size/layout,
  and every combination retains the same two radios, checked value and Tab stop.
  The existing group browser suite compares Fill widths against its parent and
  each other, and checks capped versus intrinsic Hug geometry. These are layout
  contract assertions, not a pinned screenshot comparison or visual-parity claim.

Local checks passed: direct `rustfmt --edition 2024` on the changed test,
`node --check` on both existing browser suites, `node tests/segmented_control_keyboard.mjs`,
and `git diff --check`. Cargo, Chrome, and the full shared suite were deliberately
not run; the coordinator must execute the declared Rust/browser suites. No manual
device testing or spoken screen-reader output is claimed. Pinned appearance
comparison remains outside this contract-only evidence and is still open below.

## Integration repair (checkpoint `78595e7c`)

The coordinator's log reports all three group SSR tests and all four item SSR
tests passing. The shared group browser suite then failed in the mouse/pen drag
check when it dereferenced a missing `data-segmented-face` element; the item
browser suite had not run. This is not evidence of a completed browser pass.

The group browser test now establishes Grid focus and an unpressed hover for
each pointer type, measures coordinates after focus/scroll, asserts that the
starting point hits Grid, and waits for the controller's tracking state before
moving. It still requires the Table face while Grid remains checked, using a
null-safe state predicate rather than throwing on an absent transient marker.
No production code changed. This addresses input setup and gives an explicit
state failure if tracking or the face is still absent; the underlying browser
cause cannot be confirmed without the coordinator's rerun.

Repair checks: `node --check tests/segmented_control.browser.mjs`,
`node --check tests/segmented_control_item.browser.mjs`,
`node tests/segmented_control_keyboard.mjs`, JSON parsing, and `git diff --check`.
Cargo and Chrome were not run, per assignment. The coordinator must rerun both
declared browser suites; pinned appearance comparison remains unverified.

### Follow-up after the repeated drag failure

The latest coordinator log reaches the null-safe Table-face wait and times out;
tracking alone did not establish a successful carried drag. The held-drag CDP
helper was still sending `button: 'none'` for moves despite `buttons: 1`. It now
sends `button: 'left'` consistently for held moves (unpressed hover remains
`button: 'none', buttons: 0`). The browser assertions additionally require a
carried Grid surface at pointerdown and inspect the delivered down/move events:
same pointer ID, expected mouse/pen type, primary button held, and Table client
coordinates within 1px. The unchanged-Grid and Table-face assertions remain;
no behavior assertion was removed or replaced with event delivery alone.

No component/CSS changes were made. Node syntax, the Node keyboard suite, an
offline CDP-dispatch payload assertion for mouse and pen, JSON parsing, and diff
whitespace checks passed locally. Cargo and Chrome were not run. This corrects
the contradictory input payload, but successful browser delivery and the
Table-face comparison still require the coordinator's rerun; no browser pass or
visual parity is claimed.

## Pending verification

- `cargo test --locked --test segmented_control_item --test segmented_control` covers the item examples and checked/disabled/tab-stop attributes, plus the existing group SSR cases.
- `node tests/segmented_control_item.browser.mjs` exercises the named examples, icon/label order, independent controlled updates, disabled activation, actual Tab entry into a disabled selected radio, keyboard selection out of that state, and computed radio names for visible and hidden labels. Run it against the coordinator's showcase (`SHOWCASE_URL`, default `http://127.0.0.1:8259`) with the shared CDP browser. Neither the Rust tests nor the browser suite ran in the assigned worktree.
- Visual comparison against the pinned templates and manual screen-reader and focus-indicator checks (including forced colors) remain open. The shared checklist remains open.
