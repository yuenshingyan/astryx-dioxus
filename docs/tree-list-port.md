# Tree List: keyboard navigation checkpoint

`src/tree_list/` renders a named tree with recursive items, local branch expansion, and caller-owned selection. Collapsed children stay mounted but are hidden. A single roving tab stop moves among visible items; horizontal branch keys mirror in RTL. The Project files showcase uses the pinned hierarchy and updates selection locally without opening files.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `TreeList/TreeList.tsx` (`c277c6a26efd62cd5b54ff243b8827fafc48f455`), `TreeListItem.tsx` (`55481b0a3e4648f8c74782e0bb5f1403a2ab1719`), `TreeListTypes.ts` (`da623b47710d33093e069bd228fc98b5d2ee1a32`), the spec (`6eda358e01ef92b74e78ff98de6bafbda524438a`), and the showcase (`799f6fb3b5a1a16c45cb89fd120c61300f44d392`).

All five Rust checks and the Tree List, List, and showcase-navigation Chrome suites passed. The focused suite checked the accessible tree name, exclusion of collapsed items, branch expansion, keyboard movement and selection, RTL, and the single tab stop. The type-to-select follow-up adapts `hooks/useTreeFocus.ts` (`ed70fe10895a2b2a1adfc2e9f735d47fae45e0f2`) and `utils/typeaheadMatch.ts` (`9f56314d2ecb4e27936ddde1244f827b9876833d`) at the same pin. Typing matches visible, enabled labels without selecting them. Repeated letters cycle, marked input prefers an exact match, and the prefix resets after 500 ms. Cities is an added local demo, not an upstream catalog arrangement. The CSS bundle check, all five Rust checks, and the Tree List, Dropdown Menu, and showcase-navigation Chrome suites passed.

The initial Tab entry follow-up adapts `findInitialTabbableId` in the pinned `TreeList.tsx` (spec AR1). Once the browser controller mounts, the single Tab stop starts on the first visible, enabled selected row, otherwise the first visible enabled row, otherwise the first visible row. It preserves existing row focus at mount and does not reset the stop when selection changes later. The server-rendered first-row fallback is unchanged. The showcase browser regression covers Tab into a selected nested row, skipping a disabled first row on entry, and moving the stop away from the selected row with Home.

The collapse focus return follow-up adapts the pinned AR2 behavior for retained groups. An `items` update can change a branch's `is_expanded` until that branch is toggled locally, at which point its local override takes precedence as upstream. If a collapse hides the focused row, the existing tree controller moves focus to the outermost visible collapsing ancestor. An enabled destination takes the Tab stop; a disabled destination receives focus without taking the stop from a visible enabled row. Focus elsewhere is left alone. The focused browser regression covers collapse from an `items` update and the outside-focus case; it was not run for this change.

## Catalog patterns

The five missing examples are mounted after the existing Project files and Cities examples. The pinned `packages/cli/assets/templates/blocks/components/TreeList/` template and metadata blobs were verified against the Git tree for `476a3153417dbf75c565f7df05b0784e94ddd59e`:

| Pattern | TSX blob |
| --- | --- |
| Interactive Settings | `8d6c41a6b17c222028d113fe7f267c204d9a9b9e` |
| File Tree With Icons | `ab069797787890beccb19f272e629caa0781faf2` |
| Mailbox Tree | `bd44d2528a588f4dab4f825205d87bfebfbe4029` |
| Navigation Tree | `3f148cc6c82f3231fbf366acd57e81608cbaf22c` |
| Variants | `b1fc12882e1875529735fec65becef74f90539a7` |

`TreeListWithOptions` preserves the existing `TreeList` and `TreeListItemData` signatures. It associates slots and destinations by ID path and offers `LineGuides` and `NoGuides`; both retain the existing indentation. Leaf destinations use the shared Link renderer with a native anchor by default. The treeitem remains the roving focus target, and disabled or unsafe destinations have no `href`. Destination rows accept noninteractive slot content. The settings link has a local fragment target, the icons use inline SVG, and the catalog's no-op actions show caller-owned selection in the Rust showcase.

Both focused `tree_list` SSR tests passed through `cargo-slot`, covering the new showcase markup and disabled and unsafe destinations. Focused formatting and the CSS bundle check also passed.

## Header and row descriptions

`TreeListWithOptions` accepts an optional `header` and a `row_descriptions` map keyed by the same ID paths as `row_options`. Existing `TreeList`, `TreeListItemData`, `TreeListRowOptions`, and `row_options` callers need no changes. A renderable header is a sibling of the tree, linked by `aria-labelledby`; an omitted or empty slot keeps the `label` fallback. In grid or flex, wrap the two in a layout container when they should occupy one item. Descriptions use the supporting typography and sit below the label; the treeitem and any destination refer to the description with `aria-describedby`, leaving the label and typeahead text unchanged. The tree root, row activation, and retained collapse groups still use the existing focus controller. A showcase case adapts the pinned row-name fixture to exercise branch, plain, action, and destination rows.

The source model is the pinned TreeList and TreeListItem implementation above, the English API (`23d49ef3c8293c7f617efdbd5ffd2c5e3d1e7964`), the core test (`048cc9fce91aeaff833451eff75672ad1d7280b3`), and the Chromium row-name fixture (`2b51f17e8da356868c9de0bb091cb17cbbdf3a06`). The blobs were checked against the pinned Git tree manifest.

## Density, row styling, and touch disclosure

`TreeListWithOptions` adds `TreeListDensity` (`Compact`, `Balanced` by default, `Spacious`) independently of the guide variant. The padding follows the pinned `TreeListItem.tsx`: spacing steps 1, 2, and 3 with body typography at every density and supporting typography for descriptions. `TreeList` keeps its existing props and uses the balanced/line-guides defaults. The chevron column is reserved tree-wide in any hierarchical tree, even when all its branches are collapsed. Wholly flat trees omit the column, and removing guides does not change indentation.

`row_styles` is keyed by ID path, like `row_options` and `row_descriptions`. `TreeListRowStyle::class` takes native CSS classes in place of upstream `className` and compiled StyleX classes; `style` takes inline CSS. Both apply to the painted row (including a destination anchor), not to its focus wrapper or child group. Existing item and row option structs are unchanged.

Like the pinned TreeList, the local motion controller uses the primary coarse-pointer query. It compares visible row positions across expansion commits regardless of what triggered the change: a click, the keyboard, or an `items` update. Rows glide while the affected child group fades and the chevron turns. The tree uses `--duration-medium` and `--ease-move`, falling back to `--ease-standard` as in the pinned default theme. On collapse the group leaves layout and keyboard traversal immediately while its inert paint fades out. The tree clips that paint at its bottom edge so following content can take its final place immediately. Reduced motion on a coarse pointer keeps the pinned 200 ms opacity-only fade; rows and chevrons take their final positions immediately. A fine pointer does not animate the layout or group opacity without the shared handle.

## Assignment verification and blockers

- **Existing behavior; verification only (TreeList:01–04):** density and guides compose independently; row styling is keyed by recursive ID path; header/description and slot rendering are separate from the row name; mixed trees reserve markers even when branches are collapsed and flat trees omit them. Added SSR contracts for density, markers and row styling. Enabled action rows and branches now indicate clickability on hover without replacing the selected background.
- **Existing examples (TreeList:06–11):** compared Project files, File Tree With Icons, Interactive Settings, Mailbox Tree, Navigation Tree and Variants with the pinned templates and metadata. Reused the existing examples and aligned catalog headings with the upstream titles. SSR and browser assertions cover the arrangements, keyboard action/link activation and initial navigation selection. Browser paint and manual assistive-technology checks remain open.
- **Tree-local motion (TreeList:05):** added the reduced-motion touch fade and corrected the snapshot when a branch reopens during its exit. Browser coverage samples expansion and collapse, reduced motion, fine-pointer updates, and the immediate repositioning of content outside the tree. Rapid interruption, real touch hardware and visual fidelity still require verification.
- **Blocked (TreeList:05):** `animatedLayout` needs the separately owned hook and motion runtime; do not add a TreeList-specific substitute. The shared port needs files outside this assignment (`src/hooks/use_animated_layout.rs`, `src/hooks/mod.rs`, `src/motion/animated_layout.js`, and the public export in `src/lib.rs`). With that handle, TreeList must coordinate subsequent rows and mixed content up to the caller's container for mouse, pen and touch.

The coordinator owns regeneration of `assets/astryx.css`, Rust and WebAssembly checks, and browser execution. The new SSR and browser assertions were not executed in this assignment.

## TreeList-closure-01 verification follow-up

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(the tip itself changes Stack Toast verification), `docs/queue-recovery.md`, and
current TreeList code/tests before adding coverage. The saved TreeList implementation
and tests are already present unchanged. Recovery notes contain no additional
TreeList patch to recover. No production code or showcase changes were needed.

Re-read the pinned TreeList component, item, types, English documentation, spec,
and six CLI template/metadata pairs. All 17 downloaded blobs matched the pinned
Git tree's blob hashes. The documented native adapter remains unchanged:
`TreeListRowStyle::class` carries CSS/compiled style classes in place of
`className`/StyleX inputs, and `style` carries inline declarations. This is not a
React StyleX runtime. No top-level controlled expansion API was added.

Additional executable contracts (not executed here):

- `tree_list_closure` Rust suite:
  `all_six_density_guide_combinations_preserve_recursive_anatomy` asserts all
  three densities crossed with both guide variants, retained nested groups,
  distinct open/closed branches, four reserved marker columns and two glyphs.
  Reused IDs at different depths exercise recursive identity.
  `flat_tree_ignores_leaf_expansion_and_uses_balanced_defaults` checks two flat
  leaves, including a leaf with `is_expanded`, with no markers/groups/expansion
  attributes and balanced defaults.
- Existing `tree_list` Rust suite verifies painted-row class/inline styling by
  recursive ID path, header IDs and descriptions, slots/destinations, initial
  selected navigation and catalog metadata names.
- `tree_list_closure` browser suite asserts actual AX tree header naming and
  separate item descriptions, guide background presence/absence with equal
  indentation, start/end SVG slots and native link destination, and equal
  nonzero branch/leaf marker widths before and after collapsing a branch.
- Existing `tree_list` browser suite exercises expansion, selection and
  keyboard action/link activation in the mounted catalog.

Local checks passed: standalone `rustfmt --edition 2024 --check
 tests/tree_list_closure.rs`, `node --check tests/tree_list_closure.browser.mjs`,
and `git diff --check`. Cargo, Chrome, and shared suites were deliberately not
run; the coordinator must compile/run both Rust suites and execute both browser
suites against its built showcase. No manual device or spoken-output checks are
claimed.

### Integration assertion repair

Reviewed coordinator failure at `c7b87a6aaee1b3579301425bbedc0b1c101f2998`
without merging it. Its log reports all six `tree_list` and both
`tree_list_closure` Rust tests passed. The browser suite stopped at the
page-wide assertion excluding `Button.tsx`: the Variants catalog deliberately
exposes a different row with that same label. Production rendering is unchanged.

`tests/tree_list.browser.mjs` now traverses the Project files AX node's
`childIds` and asserts that its expanded `App.tsx` is exposed while its collapsed
`Button.tsx` is absent. This preserves the accessibility contract without
rejecting identically named rows in other trees. An isolated Node execution of
the actual assertion block passed a synthetic AX graph with an exposed catalog
`Button.tsx`; negative controls rejected an exposed Project files `Button.tsx`
and a missing expanded `App.tsx`.

Local repair checks passed: both browser files' `node --check`, the isolated AX
assertion regression, and `git diff --check`. No Cargo, Chrome, background service,
or shared suite was run locally. Coordinator browser execution remains required.

## TreeList-closure-09 verification follow-up

Reviewed `AGENTS.md`, the saved result at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, recovery notes, current component,
showcase and tests. The catalog is byte-identical to the saved result; no recovery
patch is missing. Re-read the pinned Mailbox Tree, Navigation Tree and Variants
TSX and metadata via revision-qualified upstream URLs. Their TSX blob hashes
match the three hashes in the catalog table above. Existing production behavior
already implements these recipes; no production code or examples were changed.

Added verification (runtime execution deferred to coordinator):

- Rust suite `tree_list_closure`, test
  `mailbox_badges_navigation_selection_and_variant_recipes_match_the_pin`, checks
  exact ordered mailbox rows and row-local badges (Inbox 3, Unread 3, Drafts 1;
  none on Starred/Sent), Inbox expansion, exclusive initial About selection and
  the navigation labels, and identical ordered variant content with both branches
  expanded and only noGuides using the no-guide group class.
- Browser suite `tree_list_closure` compares exact per-row badge text before
  collapse, during retained collapse and after unread-row selection; checks
  exclusive initial About selection and its initial tab stop; distinguishes
  focus-only ArrowDown from Enter selection and pointer selection; compares
  both variants' labels, levels, expansion and actual painted row insets, and
  asserts increasing nested indentation. Existing assertions compare computed
  guide backgrounds (gradient versus none) and equal group indentation.

Passed locally: standalone `rustfmt --edition 2024 --check
 tests/tree_list_closure.rs`, `node --check tests/tree_list_closure.browser.mjs`,
JSON validation and `git diff --check`. Cargo, Chrome, shared suites and background
services were not run. No manual device or spoken-output checks are claimed.

**BLOCKED — TreeList:09–11 pinned appearance:** reproducible reference captures
from the pinned upstream recipes are missing. Required prerequisite: reference
images and capture commands recording viewport, scale, fonts, theme/tokens,
pointer and motion settings for mailbox badges, navigation current-page states,
and both guide variants; then coordinator-run matching Rust captures and an
executable image comparison against those references. No pixel comparison was
added without valid references. DOM/AX, computed styles and geometry tests are
behavioral evidence only, not visual parity. Parent closure remains with the
coordinator.

## TreeList-closure-05 verification follow-up

Reviewed `AGENTS.md`, the saved result at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, recovery notes, and the current
implementation before editing. No additional TreeList recovery is recorded.
Re-read the pinned component, item, types, spec, and the Showcase, File Tree With
Icons, and Interactive Settings template/metadata pairs. All ten downloaded
files matched blob hashes in the pinned Git tree. Production code and examples
were left unchanged because the tree-local motion and requested recipes already
exist.

New/extended executable assertions (execution deferred to the coordinator):

- Rust suite `tree_list_closure`, test
  `pinned_showcase_recipes_keep_row_order_depth_disclosure_and_icon_slots`, compares
  all three recipes' exact row order, structural depth and initial expansion
  with the pinned templates; checks the Tree List/title headings, two initially
  hidden Project files groups, four file-icon start slots, settings start/end
  slots and the local documentation destination. Upstream no-op actions remain
  caller-owned selection demos; upstream `#` is a local documentation fragment.
- Browser suite `tree_list_closure` checks each file/settings label and start SVG,
  collapses/reopens each branch, sends mouse presses to row padding, asserts
  exclusive selection after each leaf action, clicks Documentation and checks
  its hash destination without changing the selected settings action. Existing
  `tree_list` keyboard assertions cover Enter activation of Advanced and the
  documentation link.
- Browser suite `tree_list` pauses and samples expansion and collapse. It now
  compares all three animation timings to scoped `600ms`/`linear` glide tokens,
  checks the chevron's forward/reverse rotation keyframes, partial child opacity
  and intermediate following-row position at half-time. Content outside the
  tree must already occupy its final position during that glide. Existing
  assertions retain reversed opacity frames, inert collapse paint, reduced
  motion's 200ms fade/no travel, and fine-pointer immediate placement.

Local checks: standalone rustfmt check for `tests/tree_list_closure.rs`, Node
syntax checks for both browser suites, JSON validation and `git diff --check`.
No Cargo, Chrome, shared suite, background service, manual device check or spoken
output was run. The new runtime assertions are not claimed as passing.

**BLOCKED — TreeList:05 handle integration:** the current public TreeList props
have no animated-layout handle and the shared hook/runtime are absent. Required
prerequisite: coordinator-owned implementation of the separately owned
`src/hooks/use_animated_layout.rs`, `src/hooks/mod.rs`,
`src/motion/animated_layout.js` and `src/lib.rs` exports, plus approval to integrate
its public handle here. Do not replace the shared infrastructure with a
TreeList-local substitute. Mouse/pen/touch container-boundary coordination is
not implemented or verified by the tree-local tests.

**BLOCKED — TreeList:06–08 pinned appearance:** provide reproducible reference
captures from the pinned upstream for the three matching recipes (initial,
expanded/collapsed and selected/action states), with recorded viewport, scale,
font, theme/tokens, pointer/motion settings and capture commands. Coordinator-run
Rust captures and an executable pixel comparison against those references are
also required. No reference captures or actual image comparison are available;
DOM, AX, slot counts, animation keyframes and geometry do not prove appearance
parity. Parent closure remains coordinator-owned.

**BLOCKED — pinned appearance:** no reproducible captures from an executed
`476a3153417dbf75c565f7df05b0784e94ddd59e` reference with matching fixtures,
font/theme, viewport and scale are available for this assignment. Prerequisite:
provide those reference captures and capture recipe, plus coordinator-run Rust
captures and an executable pixel comparison. The DOM, AX and geometry assertions
above do not establish visual parity. No appearance closure is claimed; parent
closure remains coordinator-owned.
