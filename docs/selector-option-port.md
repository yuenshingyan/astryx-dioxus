# SelectorOption checkpoint

Compared with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Selector/SelectorOption.tsx`, `SelectorRowLayoutContext.ts`, the trigger sizing and renderer code in `Selector.tsx`, the SelectorOption spec, and the `SelectorOptionBasic` and `SelectorOptionShowcase` templates and metadata.

## Implemented

- **SelectorOption:01:** The stacked default and explicit inline layout already came from Item. InputGroup now forces inline through a Selector-owned context scoped to the selected value, so the popup rows still honor the caller's layout. Standalone padding centers a single label line at the size token and lets the content add height for a stacked description; grouped triggers use the group's height without block padding.
- **SelectorOption:02:** `icon_name` resolves through the shared Icon as small, decorative, secondary artwork. Existing caller-rendered `icon` takes precedence. The required rich/text label, optional rich/text description, and trailing content still flow through the same Item.
- **SelectorOption:04–05:** “SelectorOption — Basic” and “Selector Option” (catalog name `SelectorOption`) are now controlled role pickers in `examples/showcase/selector_option.rs`. Both use `render_option` for secondary descriptions; the latter also shows user icons. Both initially select Editor and keep the closed trigger's default one-line value, as upstream does.

## Verification only

- **SelectorOption:03:** The rich `SelectorWithOptions` already calls `render_option` inside its owning option row. That row owns selection and disabled interaction; the helper remains passive. The legacy native `Selector` is unchanged.
- `tests/selector_option.rs` covers rich slot order and passivity, semantic Icon presentation and artwork precedence, grouped trigger layout, and selection/disabled attributes on the owning popup rows rather than the helper.
- `tests/selector_option.browser.mjs` covers the passive row's zero inset, truncation and trailing slot, one-line vs. stacked trigger height, InputGroup height and inline ellipsis, and keyboard selection through both named examples. Browser and Rust tests were not run in this worktree; the coordinator runs them and regenerates `assets/astryx.css`.
- **SelectorOption:05:** The showcase uses the template's Heroicons 2.2.0 User outline (MIT; see `assets/licenses/heroicons.txt`). `tests/selector_option_closure.browser.mjs` captures and compares the four rendered rows against the [pinned React recipe](../tests/fixtures/selector-option-closure/README.md), pixel for pixel in Neutral light, LTR. It checks for paint in all three slots of each row. The capture excludes the owning Selector's chrome and positioning; the coordinator runs the comparison.
- Manual comparison with the published examples (including RTL icon placement and truncation) and manual assistive-technology checks remain open.

## Blocked

No implementation blockers for the assigned requirements. The checklist remains open pending verification.
