# MetadataList checkpoint

`src/metadata_list/component.rs` owns the native description list, optional title, column layout, and Show more/less button. Its private context controls item stacking and resets at a layer boundary. Horizontal orientation ignores vertical column, label, and collapse settings. Visible items retain their identity when the list expands or collapses; the button keeps keyboard focus and points to the list with `aria-controls`.

The disclosure counts item components, including conditional items and keyed loops. Following the pinned disclosure behavior (FR4), adding or removing `max_num_of_items` on a vertical list updates the visible prefix without remounting entries that remain visible. The same keyed entries are used with and without the limit. The native toggle and `MetadataListItem` markup are unchanged. Caller-authored static RSX fragments containing multiple roots are preserved as a group rather than split. Fixed column counts use a nonzero integer, and callers can localize both disclosure labels.

Compared `MetadataList.tsx`, `MetadataList.doc.mjs`, `MetadataListItem.tsx`, and all five catalog templates against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. The existing column and label defaults, runtime track styles, disclosure behavior, and native term/definition markup follow the pinned implementation for supported inputs. As at the pin, fixed counts above one take precedence over a custom label width, and horizontal mode ignores both. Rust fixed column counts preserve the existing positive-integer API. The title is rendered outside the `<dl>` without a generated heading or accessible name. The documented children are `MetadataListItem` elements, including conditionals and keyed loops.

All five showcase examples were already present and match the pinned headings and row contents by source inspection. Multi-Column uses real `Token` components (`component`, `xds`) in an `HStack` with the source's one-step gap, within the `Tags` definition. No component, CSS, or showcase changes were needed for this pass.

At the initial checkpoint, all five standard Rust checks passed. Chrome verified keyboard disclosure, focus retention, item identity, horizontal and stacked markup, and the existing item, Layout, and showcase navigation suites. The existing Rust regression test covers mount retention as the limit changes.

## Verification only

- `MetadataList:01–05`: added SSR assertions for default and fixed columns, runtime label widths, horizontal overrides, and title semantics. Existing tests cover disclosure thresholds and mount retention. Browser coverage checks actual wrapping and the accessibility tree's unnamed description lists, terms, and definitions.
- `MetadataList:06–10`: browser coverage checks the five headings and row contents against the pin, including the real tokens in the `Tags` definition. Rendered visual comparison (including the token gap), live-limit focus, cross-browser behavior, and manual assistive-technology announcements still need verification.
- No Rust build, browser test, or asset regeneration was run for this pass. The checklist remains open.

## MetadataList-closure-05 handoff (requirements 05–08 only)

Reviewed `docs/queue-recovery.md` and the saved tree at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before adding coverage. The saved
component, showcase and `metadata_list.rs` tests are unchanged in this worktree;
there was no missing production behavior to recover. Re-read the pinned component,
item, documentation, three named templates and their documentation at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Neither MetadataList nor
MetadataListItem introduces a color or size enum/prop; token color and size remain
owned by Token, not the containing list.

New focused coverage:

- `metadata_list_closure::rich_tokens_remain_inside_native_definitions_in_both_orientations`
  checks two native term/definition pairs, adjacent `dt`/`dd`, both actual Token
  roots inside the Tags definition, and the following Owner pair in vertical
  and horizontal modes. `metadata_list.browser.mjs` now also checks the actual
  Tags term and rich definition are exposed as nonignored AX `term`/`definition`.
- `metadata_list_closure::show_more_is_present_only_above_the_three_item_threshold`
  checks two, three and four supplied items: only the last case has a disclosure,
  and its visible prefix has three pairs. The existing browser suite checks
  keyboard expand/collapse, focus retention, counts, exact headings and rows.
- `metadata_list_closure.browser.mjs` contains an independent offline paint replay
  of Basic, Collapsible and Horizontal. It moves the real showcase nodes into a
  controlled Neutral capture frame, with bundled Figtree, 16px root size, DPR 1,
  an 800×800 viewport and identical pixel origins. For each example it generates
  reference and port PNGs at 420px and 180px content widths in light and dark,
  asserts exact PNG byte equality and all term/value/toggle rectangles, checks
  clip bounds and exact visible pairs, and checks Horizontal wraps only at the
  narrow width. Collapsible is compared both collapsed and expanded. The replay
  uses literal pinned spacing, typography and palette values, not port component
  classes or token variables. Capture environment is shared; component CSS is
  not. This covers component paint, not surrounding catalog headings/chrome,
  and is not an executed upstream React build or a historical catalog capture.

Replay provenance (Git blobs at the pin):

| Source | Blob |
| --- | --- |
| MetadataListBasicMetadata.tsx | `a8fe072f1dca7cbae91ab1a906725b3a5dab5ac3` |
| MetadataListCollapsibleMetadata.tsx | `d71d985326e98fad018d2f75e199f08c8e77de3e` |
| MetadataListHorizontalMetadata.tsx | `b50126fe91cfec30887b7b25d347e7b14b432a50` |
| MetadataList.tsx | `a3f85e1742b52bfdcd61306c59eb37d7635a55a7` |
| MetadataListItem.tsx | `629f6364f1d4f9ddbf721e2d9b16d9972588150f` |
| theme/tokens.stylex.ts | `ec6ecd40da08501602ad730274d028d79640a1c9` |
| neutralTheme.ts | `69b053e64622468f34212b9b3b7dc274c8f38947` |
| neutralPalettes.generated.ts | `da461a800635107c911c27676ad293e991158778` |

Local checks: both browser files pass `node --check`; the new Rust file passes
standalone `rustfmt --edition 2024 --check`; `git diff --check` passes. No Cargo,
Chrome, browser runtime, device or spoken-output checks were run for this task.
The evidence manifest declares existing and new suites for the coordinator;
rendering and raster assertions await that run. No production code, styles,
showcases, checklist or parent closure changed.

### Integration assertion repair

At integration checkpoint `56c845a7e1f1779b586eea764f6c509e4d8c6bf2`,
both declared Rust suites passed (seven existing and two closure tests). The
`metadata_list` browser suite then failed because its expected CDP list role was
`descriptionList`, while Chromium returned `DescriptionList`. The assertion now
uses the reported native AX spelling; it still requires a nonignored, unnamed
list and exact term/definition roles. No production behavior changed.

Repair checks: `node --check` passed for both declared browser suites and
`git diff --check` passed. Cargo and Chrome were not run, per assignment; browser
runtime and raster comparisons still require the coordinator rerun.

### Capture event-root repair

At integration checkpoint `fab320e77b95fe7d5aee0457ffd7223cba52c156`, the
seven `metadata_list` and two `metadata_list_closure` Rust tests and the existing
`metadata_list` browser suite passed. The capture suite failed its expanded
Collapsible exact-pairs assertion: only the three collapsed rows remained.
The fixture had moved the live nodes into a frame appended to `document.body`,
outside Dioxus's delegated-event mount root. The capture frame now stays under
the examples' original parent so native disclosure clicks can reach that root.
After a click, the fixture waits for the requested `aria-expanded` state and
fails explicitly if it is not reached before measuring or capturing. Exact row,
geometry and PNG comparisons remain unchanged; no production code changed.

Repair checks: `node --check` passed for both declared browser suites, evidence
JSON parsed successfully, and `git diff --check` passed. Cargo and Chrome were
not run per assignment. The coordinator must rerun the repaired browser suite;
no completed raster comparison or manual assistive-technology check is claimed.

## MetadataList-closure-09 handoff (requirements 09–10 only)

Read the recovery notes and compared the saved tree at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: the component and showcase
already contain both assigned patterns unchanged. No production changes were
needed. Re-read the pinned component, item, Multi-Column and Showcase templates
and their docs, Token, HStack, Stack styles and Neutral token resolutions.
The local upstream archive's MetadataList files and theme files were checked
using Git blob SHA-1 against the tree for
`476a3153417dbf75c565f7df05b0784e94ddd59e`.

Additional template provenance:

| Source | Git blob |
| --- | --- |
| MetadataListMultiColumnMetadata.tsx | `b0427676a67a00f5206caa088a7673425ac69b6b` |
| MetadataListMultiColumnMetadata.doc.mjs | `e89aef5cc8fe61ef862badeecbea07b8e108c79f` |
| MetadataListShowcase.tsx | `9198921d0177ddee07d4a536c5c5943878dddbf8` |
| MetadataListShowcase.doc.mjs | `804df8554da829dfffab57e1cce48c587ba3968b` |

`metadata_list_closure::assigned_showcase_examples_render_pinned_rows_and_real_tokens`
imports the actual showcase module and checks both headings, native pair counts,
exact scalar values, six stacked Multi-Column items and two actual tokens inside
Tags. The existing `metadata_list.browser` suite already asserts headings, row
contents, grid display, real token labels and native Tags accessibility roles.

Extended `metadata_list_closure.browser`'s independent literal-token reference
replay to both assigned examples. Showcase uses 420px/180px content widths;
Multi-Column uses 600px/280px to verify two/one columns without inventing a
responsive override below the pin's 280px minimum. Both light and dark compare
actual PNG bytes, term/value boxes, grid-item boxes, token boxes, exact pairs,
capture height and unclipped bounds. Multi-Column additionally requires two
tokens and their 4px HStack gap. The reference paints Token using pinned default
size, typography, radius and translucent Neutral background, independently of
the port classes/variables. Existing deterministic frame, font and pixel-origin
controls are retained. Captures are reproducibly regenerated in the comparison
suite; these are source replays, not historical screenshots or an executed
upstream React build. Surrounding catalog chrome is outside the capture.

Local checks: standalone rustfmt (edition 2024, skip_children) and `node --check`
for both declared browser suites, evidence JSON parsing, and `git diff --check`.
No Cargo, Chrome, service, manual device or spoken-output check was run. Runtime
and PNG comparisons await coordinator execution of the suites declared in
`closure-evidence/MetadataList-closure-09.json`. No stylesheet, component,
showcase, checklist or parent closure changed.

## MetadataList-closure-01 handoff (requirements 01–04 only)

Reviewed the recovery notes and saved tree at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`; the current component and
existing `metadata_list` Rust tests match that tree. No production change was
needed. Re-read the pinned component, item, context and documentation from the
local upstream archive, verifying their Git blob hashes against the tree for
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The documentation blob is
`4c36b94701add02039b583dcdb1cef28afde5007`; component/item hashes are above.

Added two focused tests to the existing `metadata_list_closure` suite:

- `column_and_position_matrix_resolves_native_pair_structure` crosses Single,
  Multi, fixed 1/3/11, both orientations and omitted/Start/Top positions. It
  checks exact native pair and stacked-wrapper counts, direct/wrapped placement,
  runtime fixed tracks and horizontal track suppression.
- `collapse_limit_is_runtime_data_including_zero_and_horizontal_override`
  checks eight supplied items at limits 0/1/5/8/13 in both orientations. It
  checks exact visible pairs, toggle threshold, collapsed state and localized
  disclosure text, including ignored horizontal limits.

Existing `metadata_list` tests already assert defaults, arbitrary pixel/CSS
label widths, width precedence, title markup without list naming, and keyed
conditional children. Existing browser tests exercise keyboard show-more/less,
focus/identity, wrapping and unnamed native accessibility roles. The existing
`metadata_list_closure` browser suite actually compares reference and port PNG
bytes and geometry using reproducible pinned-source replays, as described above;
no DOM assertion is offered as visual parity. No new visual claim is made.

Local checks passed: standalone rustfmt (edition 2024, skip_children),
`node --check` for both declared browser suites, evidence JSON parsing and
`git diff --check`. No Cargo, Chrome, background service, device check or spoken
output was run. The evidence manifest declares the existing executable Rust and
browser suites for coordinator execution. Parent closure remains unchanged.
Strict enforcement of required item children has the approval prerequisite
below; documented usage and the upstream's open child slot are preserved.

## API limitation

Dioxus defaults omitted RSX children to empty and does not enforce their component type. `MetadataListItem` children remain a documented contract, as in the upstream `ReactNode` slot; strict enforcement is blocked on approval of a breaking API change that would need to preserve conditionals and keyed loops.

```sh
SHOWCASE_URL=http://127.0.0.1:8135 node tests/metadata_list.browser.mjs
```
