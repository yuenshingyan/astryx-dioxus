# Item checkpoint

`src/item/` ports the presentational row with native div, li, or span roots, marker and leading/trailing slots, and plain or rich inline content. Plain text ellipsizes by default; inline descriptions yield space before labels. Static rows add no focus stop of their own.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Item/Item.tsx` (`33a18f0c2710315510d38ea5edbbb9460bfbc4bc`) and its spec (`97e278feb8560184cb1e7333555f6864039bf981`). The showcase adapts the basic rows and adds an inline metadata probe. Custom-root link rows, list marker-column integration, swipe behavior and remaining catalog arrangements are open. Delegated activation is implemented in Item-closure-09 below. Native action/link rows are added in the Item-closure-05 pass below.

Historical static checkpoint: all five standard Rust checks passed. SSR verified root and slot order; Chrome verified compact spacing, inline description truncation, RTL slot order, and List and showcase regressions. Published visual parity and manual assistive technology were not verified. The checklist remains open.

## Item-closure-01 review

Reviewed the saved baseline at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md`. The saved baseline's Item implementation is identical
to the current implementation. The historical interactive Item commit is not the
current static implementation; it was not reapplied. Fetched the pinned
`packages/core/src/Item/Item.tsx` directly; its Git blob is
`33a18f0c2710315510d38ea5edbbb9460bfbc4bc`.

No production code or stylesheet changes were needed for the existing alignment,
density, or layout behavior. Added `item_closure` SSR assertions for default
center/balanced/stacked/div, all alignment/density attributes, rich inline clamping,
empty-description fallback, and the three native root semantics. Added showcase
fixtures and `item_closure` browser assertions comparing slot centers/tops to the
text block or first line (1px tolerance), tall-slot text displacement, exact
computed padding on all four sides, inline description overflow before the label,
stacked line placement, and native root tags without extra tab stops. Existing
`item` suites remain executable regression coverage.

Verification in this assignment: standalone rustfmt, `node --check` for the new
browser suite, and `git diff --check` passed. Cargo and Chrome were not run, as
requested; the coordinator must execute `item` and `item_closure` Rust/browser
suites. Earlier checkpoint results above are historical, not this run's results.

Remaining blockers:

- Item:04 is only implemented for `div`, `li`, and `span`. `ItemTag` is a public,
  exhaustive, Copy enum; adding arbitrary element/component variants would change
  its public contract. Prerequisite: approval for that breaking extension, or an
  agreed additive root-renderer API, followed by implementation and assertions
  that a custom root link carries its required role and contains no interactive
  start/end descendants. Native-root assertions do not cover this missing path.
- Pinned appearance is unverified. Prerequisite: reproducible upstream captures
  at the pin, with viewport, DPR, theme, fonts, and state metadata, and an executable
  raster comparison of the same port states. The new geometry assertions are not
  an image comparison. No manual device or spoken-output checks are claimed.

## Item-closure-05 review

Reviewed `AGENTS.md`, this checkpoint, recovery notes, the saved baseline
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and historical interactive patch
`0bb3156357cdcee748a0856225bee429228a97eb`. Baseline/current component blobs
matched (`67446e387d7c3899e90b31ea67df62e0385f0ccc`) before this pass. The historical
patch was reviewed, not replayed wholesale: delegation, custom roots, and catalog
patterns are not silently restored. Re-fetched pinned `Item.tsx` and
`docs/specs/components/Item/Item.spec.md`; their blob hashes match the source
references above. Also read the pinned `Item.doc.mjs` prop definitions.

- **Item:05:** Added false-default highlighted/selected/disabled props and token-based
  state styles. Selection uses role-permitted `aria-selected` or `aria-current`,
  preserving caller `aria-current`. Disabled native buttons have `aria-disabled`,
  not `disabled`; disabled anchors retain role/link and tabindex 0 but lose their
  destination, target, and rel. Shared disabled-event guards block click and
  Enter/Space activation. Native nodes remain stable across disabled transitions.
- **Item:06–07:** Existing production line-limit and slot behavior was retained.
  Added SSR tests for counts 2/7/19/127 on both plain and rich content and separate
  description counts, plus automatic plain truncation and rich markup retention.
  Existing `static_row_preserves_slot_order_and_native_root` checks marker/start/
  title/description/action order. New browser fixtures assert marker-first direct
  children; icon/avatar/checkbox start content; rich title/description; and
  badge/time/metadata/action end content. Browser computed clamps assert 7/8 and
  19/20; plain label overflow asserts ellipsis and nowrap.
- **Item:08 (partial):** Added native button versus invisible anchor label surfaces,
  href precedence, validated `_self`/`_blank`, safe URL gating, and case-insensitive
  merging of safe rel tokens without duplicates. Parent-role rows keep caller-owned
  keyboard access and add no second native action. The custom-root-link branch is
  not implemented: the prior root API prerequisite remains open. No replacement of
  the public `ItemTag` enum or unapproved root-renderer API was introduced.

`item_closure` Rust adds state/default/selection, arbitrary-clamp, plain/rich,
button/anchor, disabled-markup, unsafe-URL, and parent-role assertions. Browser
`item_closure` adds sequential Tab access to disabled button and link; Enter,
Space, synthetic click and pointer-button inertness; native enabled keyboard
activation after a disabled transition; link Enter navigation; exact target/rel
attributes; and the content/clamp checks above. Existing `item` Rust/browser
suites remain regression coverage. No DOM or geometry assertion is a claim of
visual parity.

Verification performed here: standalone rustfmt, browser JavaScript syntax checks,
evidence JSON parsing, and `git diff --check`. Cargo and Chrome were not run per
assignment; all Rust/browser assertions await the coordinator. The coordinator
must regenerate `assets/astryx.css` from the edited CSS source before browser
execution; generated stylesheet edits were prohibited in this worktree.

### Integration test repair

Reviewed the coordinator's failure log for integration checkpoint
`14d989a4a4e06416a4667852d72d1d24b3d08eed` without merging that checkpoint.
Three callback-bearing SSR fixtures constructed `EventHandler` props before a
Dioxus runtime existed. Those fixtures now use `render_component`, which creates
and rebuilds a `VirtualDom` before rendering, so callback construction runs in
component scope. The disabled-link, unsafe-link, and parent-role assertions now
match Dioxus SSR's numeric `tabindex=0` serialization (rather than requiring
quotes). The disabled-button assertion now rejects any explicit tabindex in
addition to the native disabled attribute, preserving native keyboard access.
No production changes were needed for these failures.

Re-read the saved baseline and recovery notes, current implementation, and cached
pinned source/spec; `git hash-object` confirms the source/spec hashes above.
Standalone rustfmt and `git diff --check` passed for this repair; evidence JSON
was parsed. Cargo, Chrome, and shared checks remain unrun by instruction; the
coordinator must rerun the declared Rust/browser suites. The earlier integration
run failed four tests; this repair is not a claim that their rerun has passed.

### Native keyboard browser-input repair

Reviewed the failure log for integration checkpoint
`ae308ae8f0b123dec950b0e3b9d1953fc309537e` without merging it. Both focused Rust
suites passed there (1 `item` test and 11 `item_closure` tests), as did browser
`item`; browser `item_closure` timed out expecting the first enabled Enter click.
Its CDP key helper omitted the character payload needed for native Enter
activation. It now sends `text: '\r'` for Enter and `text: ' '` for Space on
keydown, matching the existing native Button browser suite. Keyup remains a
separate event; no synthetic click substitutes for the native enabled checks.
The same corrected helper exercises the disabled Enter/Space inertness checks.
No production code changed. Re-read the pinned Item source/spec, saved baseline,
and recovery notes. Browser syntax, an isolated mock-send assertion of the
helper's Enter/Space/Tab payloads, evidence JSON parsing, and `git diff --check`
passed locally. Cargo and Chrome were not run; the coordinator must rerun the
declared suites. The earlier integration results are not results of this repair.

**BLOCKED prerequisites:**

1. Item:08's root-already-a-link path needs approval/agreement on the additive
   `render_root: Option<Callback<(Vec<Attribute>, Element), Element>>` API (or
   approval to break/extend the exhaustive Copy `ItemTag` enum). Then implement
   and test a role-bearing root anchor with no second anchor and no interactive
   slot descendants. Native anchor tests do not establish this path.
2. Pinned appearance for Item:05–08 needs reproducible upstream captures at the
   pin (viewport, DPR, theme, fonts, state metadata) and an executable raster
   comparison against matching Rust states. No such reference captures/comparison
   were supplied or produced; browser execution was prohibited. No manual device
   checks or spoken-output verification are claimed. Parent closure remains with
   the coordinator.

## Item-closure-13 review

Reviewed `AGENTS.md`, this port note, `docs/queue-recovery.md`, saved baseline
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, and current `src/item/` and focused
suites. Re-fetched pinned `Item.tsx`, `Item.spec.md`, `Swipe/createSwipe.ts`,
`Swipe/swipeHost.ts`, and `Swipe/SwipeActionsLayer.tsx` from
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Item/source spec hashes still match
those above. The createSwipe and swipeHost blobs are respectively
`de727b39dcdd8b171f4cd1b708fe4c9490ad1691` and
`506b544c923cfdf768a690843dd235b29d1c9702`.

**Item:13–16 are BLOCKED, not implemented.** Current Item has native actions and
nested-control delegation but no `swipe`, `swipe_actions`, `swipe_behavior`,
Swipe bridge, gesture attachment, or action state. The saved baseline contains
no swipe either; the historical interactive patch did not port Swipe. Therefore
there is no existing open-row behavior to verify, and no executable swipe fixture
to extend without first implementing the absent shared runtime.

- **Item:13:** No assertions establish content-touch dismissal without activation
  or press paint, outside press, outside-focus scrolling, or Escape dismissal.
- **Item:14:** `.astryx-list` already specifies `overflow-inline: clip` in
  `item-list-toolbar-chat.css`; this is source inspection only, not a browser
  clipping comparison. No swipe verbs exist to duplicate in accessible controls,
  and no swipe role/delegation gate exists to test.
- **Item:15:** No action-ID/open/settling state or import-gated `create_swipe` API
  exists. Upstream's `createSwipe.ts` brings `SwipeActionsLayer` synchronously;
  Item imports only the lightweight host contract for its modern attachment.
- **Item:16:** Neither deprecated prop nor its lazy-loaded layer exists. Upstream
  Item retains `lazy(() => import('../Swipe/SwipeActionsLayer'))`, defaults legacy
  behavior to reveal, and skips legacy actions/behavior when modern swipe exists.

Exact prerequisite: authorize `src/swipe/` and `src/lib.rs` for the upstream-owned
shared Swipe implementation and exports before implementing these Item adapters,
then verify the dismissal, role/accessible-verb, ID stability, import/first-paint,
and legacy precedence/load comparisons. Alternatively, explicitly approve moving
that upstream ownership under `src/item/`; the project instructions prohibit that
adaptation without approval. No dependency or ownership change was assumed.

Existing executable suites declared in `Item-closure-13.json`: Rust `item` and
`item_closure`, browser `item` and `item_closure`. For example,
`static_row_preserves_slot_order_and_native_root` checks trailing action markup
and slot order, and `delegated_row_ignores_own_actions_and_adds_no_control_or_tab_stop`
checks delegation markup; neither proves swipe behavior. Browser suites cover
static layout/native and delegated controls, not swipe. No placeholder tests or
production changes were added. JavaScript syntax, evidence JSON parsing, and
`git diff --check` were run; Cargo and Chrome were not run by instruction. Shared
checks remain coordinator-owned.

Pinned appearance is separately BLOCKED on reproducible upstream captures
(pin, viewport, DPR, theme, fonts, state metadata) and an executable raster
comparison against matching port states. No raster comparison, manual device
check, or spoken output is claimed. Parent closure remains with the coordinator.

## Item-closure-09 review

Read the project instructions, saved baseline `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`,
recovery notes, pinned Item source/spec, and pinned Swipe `createSwipe.ts` and
`swipeHost.ts`. The cached Item source/spec hashes match the pin references above.
Reviewed historical `0bb3156357cdcee748a0856225bee429228a97eb` delegation rather
than replaying its standalone DOM runtime. Current Item had no delegation/swipe.

- **Item:09:** Added additive `interactive_ref: Option<Signal<ClickableContainerRef>>`.
  The signal provides prop identity for the existing mounted-control ref. Item
  reuses `use_clickable_container` for native guards/deferred control activation;
  it does not create a second delegation runtime. Both `onclick` and `href` are
  discarded before action selection, including parent-role rows. The label stays
  a span and the root adds no tabindex. Caller root event listeners are chained.
  Nested-control disabled behavior remains caller-owned, as for the shared hook.
- SSR `delegated_row_ignores_own_actions_and_adds_no_control_or_tab_stop` asserts
  one input, no anchor/button/action class/href/tabindex, and the container marker.
  Browser `item_closure` asserts sequential Tab visits input, independent button,
  then the following control; Space activates the input; native padding click
  activates it once; direct and independent controls do not double-delegate;
  conflicting onclick count and location hash remain unchanged; disabled surface
  delegation is inert. Showcase exposes these probes. Assertions await execution.
- **Item:10–12 BLOCKED:** Upstream owns action definitions, attachment, gesture,
  and panels in `Swipe/`, not `Item/`. No corresponding Rust Swipe module or public
  create_swipe API exists. The allowed paths exclude `src/swipe/` and `src/lib.rs`.
  Prerequisite: authorize those paths for a shared Swipe port and public exports,
  then port/test the action payload, reveal/commit/variants/removal, reusable
  definitions, touch/pen/trackpad gating, vertical scrolling, and RTL direction.
  Putting these independent owners under `src/item/` instead requires explicit
  ownership-change approval. No swipe behavior is claimed or placeholder added.
- Pinned appearance remains BLOCKED on reproducible upstream captures (pin,
  viewport, DPR, fonts, theme, state metadata) and an executable raster comparison
  with matching Rust states. DOM assertions above are not visual evidence.

Local verification: standalone rustfmt, `node --check tests/item_closure.browser.mjs`,
and `git diff --check`. Cargo, Chrome, device checks, and spoken output were not
run or claimed. Coordinator must execute `item` and `item_closure` Rust/browser
suites. No CSS changed; parent closure remains coordinator-owned.

## Item-closure-21 review

Reviewed `AGENTS.md`, this note, recovery notes, saved baseline
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, current Item source and focused suites.
Read the pinned Item source/spec; cached Git blob hashes match the references
above. Fetched `packages/cli/assets/templates/blocks/components/Item/ItemWithMetadata.tsx`
at `476a3153417dbf75c565f7df05b0784e94ddd59e` (Git blob
`d7a8cadd644872ef7eb617a87a80e3b5e296fd72`). The saved showcase lacked this recipe;
current Item already supports its static slots, highlighted and selected states.
No reusable production component or CSS changes were necessary.

Added and registered `ItemWithMetadata` in `examples/showcase/item.rs`: exact
build/memory/sync labels and descriptions, success/check, warning/warning and
error/error leading icons, secondary `2m ago` text, Warning/warning badge and
Action/error badge, with only memory highlighted and only sync selected. The
native wrapper adapts upstream's zero-gap Stack; existing demo metadata styling
adapts secondary Text without claiming another public component migration.

Executable Rust suite `item` adds
`metadata_recipe_preserves_status_text_tones_slots_and_states`, asserting three
rows, exact text and slot order, semantic icon tokens, state isolation, decorative
icon markup, two badge variants and no controls/tab stops. Registration coverage
is extended in `item_examples_mounts_catalog_recipes_including_metadata`.
Browser suite `item` compares the metadata status/content/state/slot matrix:
exact labels/descriptions/end text, icon semantic tone/16px width/aria-hidden,
badge variants, highlighted/selected state isolation, zero focusable controls,
and start/content/end physical ordering. These assertions await coordinator
execution and do not prove pinned appearance.

Local checks: standalone rustfmt, `node --check tests/item.browser.mjs`, JSON
parsing and `git diff --check`. Cargo, Chrome and the shared suites were not run
by instruction. No manual device or spoken-output checks are claimed. Parent
closure remains coordinator-owned.

**BLOCKED (Item:21 pinned appearance):** reproducible upstream reference captures
for this recipe were neither supplied nor produced. Exact prerequisite: captures
rendered at the pin with viewport, DPR, theme, font and state metadata, and an
executable raster comparison of the matching Rust recipe against them. The DOM
and slot geometry matrix is explicitly not that comparison.

## Item-closure-17 review

Read `AGENTS.md`, this port note, `docs/queue-recovery.md`, and the saved result at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. Reviewed its Item/showcase against the
current implementation rather than replaying historical work. The saved showcase
has the three basic labels/descriptions but no trailing timestamps; the current
showcase adds other closure probes but still lacked the four named catalog recipes.
Existing Item slots, native actions, selection and compact density already support
the recipes: **no `src/item/` changes were necessary**.

Read the pinned Item source/spec (hashes above), its density/slot/token rules, and
fetched the four templates from
`packages/cli/assets/templates/blocks/components/Item/` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`:

| Template | Git blob |
| --- | --- |
| `ItemBasicItem.tsx` | `d68ff07020a30600b66b020f83a7cb13852b1a09` |
| `ItemDocumentTabs.tsx` | `8835cce45e5c343d661af757f75fb904db15a45d` |
| `ItemShowcase.tsx` | `d4d68c333306d5ba634efe12443d56267067b2b4` |
| `ItemWithMedia.tsx` | `aacf5154914cb7a9e4d01dc3b1c71d518dbb8dbe` |

Also fetched `packages/core/src/theme/tokens.stylex.ts`; the recipe uses existing
spacing, secondary text/icon, border and selection tokens, not a new palette.

- **Item:17:** `ItemBasicItem` preserves the exact three label/description pairs
  and adds the missing Today/Yesterday/Fri trailing text.
- **Item:18:** `ItemDocumentTabs` adds compact/current/selected rows, leading
  outline document artwork, accessible named ghost close buttons, preserved close
  space, active-adjacent hidden separator, visible inactive separator, a shrinking
  horizontal scroll strip, and a non-scrolling external add button. Demo-scoped
  CSS implements hover/focus-within reveal on fine-hover devices; coarse/no-hover
  devices keep controls visible. It does not relocate or claim to port the shared
  upstream `useContainerReveal` hook. Selection and action callbacks are static
  demonstrations, as in the pinned template; application document state is not
  owned by this reusable component.
- **Item:19:** `ItemShowcase` adds the exact four pinned row compositions, using
  existing Avatar (40px), Badge, Icon and Item APIs, including the selected document
  and compact user row. Outline artwork is local SVG, not a network dependency.
- **Item:20:** `ItemWithMedia` adds the pinned Ada/Grace/review rows, with two 24px
  leading avatars and a semantic info icon, purple Owner/blue New badges and Online
  text. No new primitive or dependency was introduced.

Extended executable suites **Rust `item` and browser `item`**. Rust renders the
actual showcase functions in a VirtualDom (no copied test-only recipe), asserting
exact text/order, slot and action counts, compact/selected/current attributes,
named controls and avatar sizes. `item_examples_mounts_all_four_catalog_recipes`
also verifies registration. Browser compares the basic triplets, showcase/media
composition matrices, document density/selection/glyph/padding/visibility and
separator heights. CDP mouse movement reveals an inactive close and compares
before/after reserved close and label dimensions; a 260px strip must have overflow,
positive scrollLeft and an external add button still inside the host. Existing
static compact/ellipsis/RTL assertions are retained. These are behavioral and
geometry checks, **not visual parity**.

Local verification: standalone rustfmt, `node --check tests/item.browser.mjs`,
evidence JSON parsing, and `git diff --check`. Cargo and Chrome were not run by
instruction; all Rust/browser assertions await coordinator execution. The shared
check suite is also unrun. Coordinator must regenerate `assets/astryx.css` before
browser execution; this assignment does not edit the generated stylesheet.

**BLOCKED (all four requirements' pinned appearance):** no reproducible upstream
captures for these four recipes were supplied or produced. Prerequisite: reference
captures rendered at the pin with viewport, DPR, theme, font and state metadata,
and an executable raster comparison of matching Rust output against those captures.
The added DOM/geometry tests cannot substitute for that comparison. No manual device
checks or spoken-output verification are claimed. Parent closure remains with the
coordinator.

## Current extraction adjustment

The pinned `Item/Item.tsx` imports `Link/computeTargetAndRel.ts`. The saved Rust
candidate instead duplicated that utility inside Item. This extraction reuses the
existing Link-owned helper through a crate-private re-export. It does not change
that helper or move its ownership.

The pinned helper compares exact rel tokens. Therefore `NOOPENER` remains in the
output and does not replace the added lowercase `noopener`. The new Rust and
browser Item tests assert that exact pinned result instead of the saved
case-insensitive result.
A shared-helper regression also covers JavaScript whitespace. All other Item
assertions remain intact. The historical checkpoint descriptions above retain
their original context; this adjustment supersedes their rel-normalization detail.
Custom roots, Swipe, independent appearance, device/speech and parent gates remain
open.
