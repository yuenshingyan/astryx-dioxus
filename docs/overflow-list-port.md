# Overflow List: single-row checkpoint

Compared against [Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e): `packages/core/src/OverflowList/{OverflowList.tsx,OverflowList.doc.mjs}`, `packages/core/src/hooks/{useOverflow.ts,computeOverflow.ts}`, the component spec, and the six CLI templates. The checklist remains open.

## Implemented in this assignment

- **05 (keys):** `items` remains a required `Vec<Element>`. Supply one element per item and distinct, stable Dioxus root keys for dynamic items. Both render rows now key their wrappers from the supplied keys, so retained items can move without remounting. Unkeyed static items keep the positional fallback; removing a collapsed visible item still unmounts that copy.
- **07, 08, 10–12:** The showcase contains the capped toolbar (three actions and a dropdown remainder), collapse-from-start steps (retain the trailing steps), resizable badge tags, resizable dropdown actions, and the resizable five-button `OverflowList` with a `+N more` indicator. Menu rows use the original indices to resolve action labels; the list does not own the action handling.

## Existing behavior: verification only

- **01 (partial), 02, 03, 04 (partial):** Self observation, single-line layout, collapse from end (default) or start, all eleven shared `SpacingStep` values (default `Two`), and arbitrary nonnegative integer floor/cap already exist. The floor defaults to zero and overrides a contradictory cap; unset cap is uncapped. The current checkpoint applies the cap to the pre-measure render too, unlike the upstream spec.
- **05 (visible indicator):** The visible renderer receives collapsed child/index entries in input order and is not rendered while all items fit. The inert measurement copy calls the same renderer with all items to reserve indicator space, as the pinned implementation and spec explicitly require. Keep this renderer pure, and avoid fixed DOM IDs or mount-side effects in either measurement copy.
- **06:** `OverflowListWithNotifications { list, on_overflow_change }` keeps the existing `OverflowListProps` API intact. The measured key/index sequence, not the callback identity or content, determines reports. Initial fit and unchanged overflow are silent, same-count changes report, and growing back to fit reports an empty vector. For a standing menu, omit `list.overflow_renderer` and use the reported indices to update that menu's items instead of adding a second trigger.

## Blocked or unresolved

- **01 (parent), 04 (explicit rows), 09 (Multi-row Tags):** Parent observation and bounded wrap belong in the existing measurement controller. Required paths outside this assignment are `src/hooks/use_overflow.js` (measurement target, content box and row packing/height) and `src/hooks/use_overflow.rs` (measurement result carrying row height). A new public behavior enum would also need re-export from `src/lib.rs`. No partial multi-row example or duplicate controller was added.
- **05 (literal callback invocation constraint):** The checklist says the renderer receives only hidden items and is called only while overflowing; the pinned implementation deliberately also calls it with all items for sizing, even when the visible list fits. If the checklist must also govern measurement invocations, a decision on an alternate sizing contract is needed. This assignment keeps the upstream measurement behavior and does not claim strict invocation parity.
- React keys are represented by Dioxus root keys; the existing `Element` type does not enforce a single root or a supplied key. The scope does not include changing the public item or notification props shape.

## Closure assignment `OverflowList-closure-01`

Re-read the pinned `OverflowList.tsx` and `OverflowList.doc.mjs` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Reviewed saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (a Stack Toast runner mapping fix,
not an OverflowList implementation) and `docs/queue-recovery.md` before editing.
No production changes were needed for existing single-row behavior.

- **01 (partial):** Existing browser suite `overflow_list` checks end-prefix and
  start-suffix retention on shrink and self-width grow-back. Added explicit default
  `data-collapse=end` assertion. **BLOCKED:** `observeParent` is absent. Permission
  to edit `src/hooks/use_overflow.js`, `src/hooks/use_overflow.rs` and `src/lib.rs`
  is required for the shared controller and behavior re-export, as well as approval
  for extending public `OverflowListProps` (existing struct literals would need
  new fields). No duplicate component-local controller was introduced.
- **02:** Existing `each_gap_uses_its_shared_spacing_token` asserts all eleven
  token mappings. Browser assertions now compare computed default gap to `8px`
  before and after collapse; existing badge example asserts `4px` for gap 1.
- **03:** Added SSR assertions for default floor zero, uncapped 17-item order,
  zero cap, arbitrary 11/13 bounds, floor-over-cap, `usize::MAX` clamping, empty
  input, and exact retained indices on both collapse edges. Counts remain Rust
  nonnegative integer item counts, not a finite set of presets.
- **04 (partial):** Added browser comparisons of computed `row`/`nowrap` and
  child rectangles (left-to-right, common vertical center) before and after
  collapse. These verify existing horizontal single-line behavior only.
  **BLOCKED:** no `max_rows` prop or bounded-row packing exists. The same shared
  hook/export scope and public-props approval above are prerequisites. Explicit
  `maxRows=1` and `maxRows>1` cannot currently be exercised via the public API.

Coordinator suites: Rust `overflow_list`, browser `overflow_list`. Cargo and Chrome
were not run for this assignment as instructed; added assertions await coordinator
execution. Local `node --check tests/overflow_list.browser.mjs`,
`rustfmt --edition 2024 --check tests/overflow_list.rs`, JSON parsing, and
`git diff --check` passed. Geometry/token assertions are not pinned visual parity. No reproducible
pinned reference captures or image-comparison fixture were supplied; appearance
closure would additionally require reference captures with viewport, DPR, theme,
font and state metadata and an executable reference-versus-port raster comparison.
No manual device or spoken-output checks are claimed.

## Closure assignment `OverflowList-closure-05`

Reviewed `AGENTS.md`, the recovery notes, saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (unrelated Stack Toast runner
mapping), and pinned `OverflowList.tsx`, `OverflowList.doc.mjs`,
`OverflowListCappedToolbar.tsx`, and `OverflowListCollapseFromStartList.tsx`
at `476a3153417dbf75c565f7df05b0784e94ddd59e` before editing.
Existing library behavior was retained; only tests, showcase coverage and evidence
were extended.

- **05:** New SSR test
  `visible_renderer_receives_original_hidden_children_indices_and_keys_in_order`
  compares exact hidden indices for both edges, checks supplied child keys/content,
  and separately checks the all-item sizing invocation. Existing browser
  `overflow_list` compares retained DOM node identity after keyed reorder; existing
  `default_gap_and_uncapped_items_with_no_visible_indicator` checks no visible
  indicator on fit. **BLOCKED for the literal invocation requirement:** pinned
  upstream calls `overflowRenderer(allItems)` for sizing even without overflow.
  The current port does too. Approval of that measurement exception, or a decision
  approving an alternate sizing contract, is required. `Vec<Element>` is required;
  one-root/stable-key usage is documented rather than type-enforced. Requiring it
  structurally would require approval for a public item API change.
- **06:** Existing browser assertions cover initial silence, same-count reorder,
  callback replacement silence, and one empty report after grow-back. Added an
  existing-menu showcase fixture (no list-owned renderer) and browser comparisons
  of its menu to `Always available` plus the collapsed suffix. A same-count hidden
  `Item D` → `Item E` replacement must produce exactly the second report while
  leaving visible buttons unchanged. Unrelated render must leave the count at one.
  Widening must produce exactly the third report and remove hidden menu items,
  retaining the original trigger node and exactly one menu anchor throughout.
  Menu assertions actually open the menu and compare menuitem labels; Escape
  must return focus. These are executable automated assertions, not spoken-output
  or manual-device evidence.
- **07:** Existing capped-toolbar assertions compare the three visible actions
  and dropdown remainder to the pinned action arrays. Extended assertions check
  the exact named heading and maintain that ceiling/menu after both 740px and
  520px ample-width states.
- **08:** Existing start-edge assertions compare retained items to the ordered
  step suffix. Extended assertions check the exact heading, shrink again to
  200px and compare the newest/end suffix and hidden count, then widen to 600px
  and compare all five steps in order.

Declared coordinator suites: Rust `overflow_list`, browser `overflow_list`.
Cargo and Chrome were intentionally not run. Local syntax/format validation:
`node --check tests/overflow_list.browser.mjs`,
`rustfmt --edition 2024 --check tests/overflow_list.rs examples/showcase/overflow_list.rs`,
JSON parsing and `git diff --check`. Runtime assertions await coordinator execution.

Integration repair: the coordinator reported E0382 in the renderer-entry SSR
fixture because RSX consumed `item.child` while its key attribute also borrowed
it. The fixture now renders a clone, retaining the original for the key
assertion. No production code changed. Standalone rustfmt, browser syntax, JSON
parsing and whitespace checks passed; Cargo and Chrome remain coordinator-only.

Browser integration repair (`aede4992500b33def5450ac10f1cbdca7684d619`):
all seven focused Rust tests passed in the coordinator run. The browser timed out
waiting for all five steps after setting the start-edge Card to 600px: its pinned
300px Center remained unchanged, allowing flex-shrink to constrain the Card.
The test now widens both Center and Card, asserts the Card's actual bounding width
is at least 599px, then compares all five ordered step labels. No library or
showcase production code changed. Re-read the pinned implementation, docs and both
assigned CLI templates for this repair. Browser syntax, evidence JSON and whitespace
checks passed locally; Cargo and Chrome were not run, and repaired runtime
verification remains coordinator-owned.

**Pinned appearance remains BLOCKED:** reproducible upstream reference captures
for the capped and start-edge examples, including viewport, DPR, theme, fonts and
state metadata, and an executable reference-versus-port image comparison are
required. No such reference images are supplied here; no DOM or geometry assertion
is presented as visual parity. Parent closure is left to the coordinator.

## Verification

`tests/overflow_list.rs` adds SSR assertions for the default gap, all spacing tokens, uncapped fit-state markup, the inert copy, and floor-over-cap precedence. `tests/overflow_list.browser.mjs` covers shrink/grow, indicator geometry and accessibility exposure, notification deduplication, same-count reorder, callback replacement without a repeat report, visible DOM identity on reorder, start-edge retention, badge resize, the fixed cap despite ample width, and keyboard opening, menu contents, and Escape focus return for both dropdown examples. The coordinator's first SSR run passed the spacing and bounds tests, but the fit-state fixture constructed its callback before Dioxus had a runtime. The fixture now creates it during the root render and checks that the indicator appears only in the sizing copy. The repaired SSR test and browser suite are pending coordinator verification. Earlier single-row Chrome results predate the notification, keyed wrapper and example changes.

Manual checks remain open: compare the named examples against the pinned originals, including theme and RTL; exercise resize handles and keyboard/screen-reader behavior across engines; check focus when a focused item collapses. Upstream first-paint timing, batched measurement, and resize-loop deferral are not claimed by this Dioxus controller.


## Closure assignment `OverflowList-closure-09`

Read `AGENTS.md`, recovery notes and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast runner mapping,
not missing OverflowList work). Re-read pinned core `OverflowList.tsx`,
`OverflowList.doc.mjs` and the four assigned CLI templates at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Inspected the existing component,
showcase, CSS, shared measurement controller and focused suites. No production
code was changed: the three single-row examples already exist.

- **09 — Multi-row Tags: BLOCKED.** The pinned template uses ten info tags,
  gap 1, `maxRows={2}`, a neutral `+N` badge and a 260px resizable Card.
  The port has no `max_rows` prop, row-height measurement, bounded row packing
  or named multi-row showcase. Required prerequisites: permission to modify
  `src/hooks/use_overflow.js` and `src/hooks/use_overflow.rs` (outside this
  assignment's allowlist), and approval to extend the public
  `OverflowListProps` API used by existing struct literals. No fake two-row
  CSS-only example or duplicate component-local controller was added.
- **10 — Badge Tags:** Existing browser suite `overflow_list` compares the
  exact visible prefix and `+N` remainder at 170px, gap 4px, and all five
  ordered tags at 640px. Added assertions for the named heading, computed
  horizontal resize/hidden overflow/80px minimum, nonempty retained tags and
  remainder, in-row bounds and common vertical center, further 120px prefix/count and
  monotonic retained count, and removal of the count badge on grow-back.
- **11 — Dropdown Actions:** Existing `overflow_list` compares all six actions
  at 700px, prefix retention at 200px, trigger count and exact hidden suffix
  menu labels, ArrowDown opening, Escape focus return and trigger removal on
  grow-back. Added the named heading and computed horizontal resize/hidden
  overflow/100px minimum assertions. These are toolbar behavior checks, not
  action-business-logic or visual-parity claims.
- **12 — Showcase:** Existing `overflow_list` compares all five buttons at
  400px, the ordered prefix at 170px and exact `+N more` text, then grow-back
  and indicator removal via exact button-list comparison. Added the exact
  `OverflowList` heading assertion. Existing Rust suite `overflow_list` checks
  fit-state indicator absence and hidden renderer entries with original
  children/keys/indices for both collapse edges.

**Pinned appearance for 09–12 remains BLOCKED:** no reproducible upstream
reference captures for these four examples were supplied. Required prerequisite:
reference images with pinned revision, viewport, DPR, theme, fonts and state
metadata plus an executable reference-versus-port raster comparison. DOM,
computed-style and rectangle assertions above do not prove visual parity.

Declared executable coordinator suites: Rust `overflow_list`, browser
`overflow_list`. Cargo and Chrome were intentionally not run; all browser
assertions await coordinator execution. Local `node --check
 tests/overflow_list.browser.mjs`, evidence JSON parsing and `git diff --check`
passed. No background service, manual device or spoken-output check was run.
Parent closure remains coordinator-owned.

Integration repair for checkpoint `77a40fdedd103fee728cb7b16a394e834be1f1af`:
the coordinator's seven Rust tests passed, but the added badge geometry assertion
incorrectly required equal top edges. Visible items have block wrappers containing
inline-flex badges, whereas the count badge is a direct flex child; their heights
can differ under the existing `align-items: center`. The browser assertion now
compares vertical centers and explicitly checks nowrap, ordered non-overlapping
rectangles and horizontal containment. It retains the exact prefix/count checks;
no production code changed. Local browser syntax, evidence JSON parsing and
whitespace checks passed. Cargo and Chrome were not run; the repaired runtime
assertion awaits coordinator execution. Multi-row/API-scope and pinned-reference
blockers above remain unchanged.

Integration repair for checkpoint `ded61664bd8ed00a44e29289d5c5d70121a05efe`:
the coordinator again passed all seven Rust tests but failed the badge geometry
assertion. Inspection found that waiting only for `+N` can accept the old 300px
collapsed state immediately after requesting 170px, before ResizeObserver and
Dioxus commit the new count. The test now waits for both an indicator and
horizontal containment at each shrink (170px and 120px), rather than sampling a
potentially stale count or relying on three animation frames. Persistent overflow
still fails the bounded wait; exact prefix/count, nowrap, non-overlap and centered
geometry assertions remain. Geometry is now compared as named fields for useful
failure diagnostics. This is a test synchronization repair, not a production
change or a claim of runtime success. Re-read the six pinned source/doc/template
files for this repair. Local Node syntax, JSON and whitespace checks passed;
Cargo and Chrome were not run. Runtime verification remains coordinator-owned.
The multi-row/API-scope and pinned-reference prerequisites remain BLOCKED.
