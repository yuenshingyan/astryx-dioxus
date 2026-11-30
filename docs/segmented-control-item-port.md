# Segmented Control Item checklist follow-up

Source compared at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: [item implementation](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/SegmentedControl/SegmentedControlItem.tsx), [item API](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/SegmentedControl/SegmentedControlItem.doc.mjs), and [the two item templates](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/SegmentedControlItem). See the [group port notes](segmented-control-port.md) for group behavior and remaining group differences.

## Implemented (05–06)

- `SegmentedControlItemBasic` (**SegmentedControlItem — Basic**) shows Board, List, and Timeline as label-only choices, initially on Board.
- `SegmentedControlItemShowcase` (**SegmentedControlItem**) centers the same choices with their named icons and adds a disabled Chart option. Each example owns a separate controlled value and uses the existing item API. A separate example starts with a disabled selection so its Tab behavior can be exercised without changing either pinned template.

## Verification only (01–04)

No component or CSS changes were needed for these rows. The item already requires `value` and `label`, derives its checked radio state from the group, and renders a visible label or uses that label as `aria-label` when hidden. An optional decorative icon precedes the text. The selected segment retains `tabindex="0"` even when individually disabled; it uses `aria-disabled`, not the native `disabled` attribute, and activation is guarded. The parent sets the `sm`/`md`/`lg` size and Hug/Fill layout; the item has no independent variants. Existing group tests cover the parent size attributes and Hug/Fill geometry.

## Pending verification

- `cargo test --locked --test segmented_control_item --test segmented_control` covers the item examples and checked/disabled/tab-stop attributes, plus the existing group SSR cases.
- `node tests/segmented_control_item.browser.mjs` exercises the named examples, icon/label order, independent controlled updates, disabled activation, actual Tab entry into a disabled selected radio, keyboard selection out of that state, and computed radio names for visible and hidden labels. Run it against the coordinator's showcase (`SHOWCASE_URL`, default `http://127.0.0.1:8259`) with the shared CDP browser. Neither the Rust tests nor the browser suite ran in the assigned worktree.
- Visual comparison against the pinned templates and manual screen-reader and focus-indicator checks (including forced colors) remain open. The shared checklist remains open.
