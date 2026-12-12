# Collapsible checkpoint

The standalone Collapsible supports controlled and uncontrolled disclosure. Its native button owns the expanded state and points to the retained content node. A disabled trigger is perceivable but skipped in the tab order and cannot toggle. Leading chevrons mirror in RTL, and reduced motion removes the rotation transition.

For the pinned spec’s AR4, a web close now reads the panel’s actual focus before applying `hidden`, rather than inferring it from bubbling events. After the close commits, focus returns to the trigger only if it was inside when the panel closed and hasn’t moved to another control. Opening does not move focus. Renderers without a browser DOM retain the existing event-based recovery.

Source at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Collapsible.tsx` (`d38788c9503c4282eb81d231ace3ed285f42e050`), spec (`584e98f1f2f22d9a498770102610dbac798593c6`), and `useCollapsible.ts` (`d39c2eb9779d2ed9602262568c63d081e5230cd4`). [CollapsibleGroup](collapsible-group-port.md) owns grouped selection. Shared touch press behavior is outside this follow-up.

SSR covers the trigger-to-panel relationship and retained hidden content. The existing Chrome suite covers keyboard toggle, retained input state, controlled focus return, disabled behavior, RTL, reduced motion, and accessibility-tree exposure. It now includes regression cases for owner-set close when a child stops `focusin` or `focusout` from bubbling, and for preserving outside focus on open. The new cases were not run in a browser for this follow-up. Published visual parity and spoken output remain unverified; the checklist remains open.

## Named examples

Compared the component, its group and state hook, the spec and English docs, and all seven template sources and `.doc.mjs` files at the pin. The [showcase](../examples/showcase/collapsible.rs) combines six arrangements restored from `5db681d` with the custom disclosure added alongside the public hook. The prior interaction fixtures remain in place:

| Item | Pattern |
| --- | --- |
| 05 | **Controlled:** parent-owned Profile/Security/Billing selection, with Previous/Next and a step indicator. Like upstream, the owner refuses requests to clear the current step. |
| 06 | **FAQ:** four billing rows with built-in dividers and default balanced density, and body-semibold question labels. |
| 07 | **useCollapsible — Custom Disclosure:** a release checklist that composes a Card, Button, and conditional details region with the [public headless hook](use-collapsible-port.md). Browser and visual checks remain open. |
| 08 | **Multiple Mode:** three Cards with independent disclosure; Features and Pricing start open. |
| 09 | **Collapsible:** three single-mode rows sharing one Card; Notifications starts open. |
| 10 | **Single Mode:** one disclosure trigger per Section, using the trigger's default heading typography; General starts open. |
| 11 | **With Dividers:** three flat deployment rows with caller-placed Dividers and supporting metadata below each answer. |

## Verification only

- **01:** Existing controlled requests, uncontrolled updates and notifications, and group precedence were checked against the source. The new SSR/browser assertions cover standalone defaults without a group, standalone change notifications, and group notification precedence with conflicting standalone props.
- **02:** The existing disabled trigger guard, dimming, `aria-disabled`, and `tabindex=-1` leave open content visible. The browser test now includes real Tab navigation past an open disabled row.
- **03 (explicit positions and standalone default):** Existing end and leading RTL indicators were checked against the source; the browser assertions check their open/closed rotation and RTL mirroring.
- **04 (without a handle):** The existing always-visible trigger controls retained children via `hidden`. The added browser case checks that a following row moves immediately with normal motion preferences.

## Blocked

- **03 (group inheritance):** Dioxus currently resolves both omission and explicit `End` to `CollapsibleChevronPosition::End` before rendering. Distinguishing them requires an approved public prop change (such as `Option<CollapsibleChevronPosition>`) so that a child can still explicitly override a group's `Start`. The group presentation context would then supply the default and continue resetting inside children.
- **04 (animated layout):** No shared `AnimatedLayout` handle or commit-time measurement protocol exists in the port. The upstream owners are the shared `hooks/useAnimatedLayout` and `motion/animatedLayout` modules, not Collapsible. The corresponding out-of-scope Rust work is `src/hooks/use_animated_layout.rs`, `src/hooks/mod.rs`, `src/motion/animated_layout.rs`, `src/motion/layout_change_snapshot.rs` (or a renderer-specific commit adapter), and `src/lib.rs`. A local height transition would not meet the shared layout contract.

Targeted rustfmt, JavaScript syntax, and whitespace checks only. No Rust build, SSR execution, browser run, visual review, or CSS bundle regeneration was performed in this queue.

## Collapsible-closure-01 evidence

Reviewed the saved baseline at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` and
[queue recovery notes](queue-recovery.md) before extending tests. Re-fetched the
pinned component, state hook, and spec; their Git blob hashes match the three
source hashes recorded above. Existing implementation already supplies standalone
and group state ownership, disabled behavior, explicit chevron placement, retained
children, and immediate layout without a handle. No production code was changed.

[The manifest](closure-evidence/Collapsible-closure-01.json) declares executable
suites for coordinator execution:

- `collapsible` SSR adds `disabled_default_open_keeps_trigger_and_children_visible`
  (expanded, aria-disabled, visible retained children, no native disabled) and
  `controlled_state_beats_conflicting_default_and_positions_order_the_chevron`
  (both controlled states against opposite defaults, both positions, glyph paths,
  decorative cue, one trigger, retained children).
- `collapsible` browser now exercises explicit start and default end in both LTR
  and RTL, open and closed. It compares glyph paths, computed rotations/scales,
  and arrow/label centers, and verifies the trigger remains visible on close.
  Its existing notification, disabled opacity/Tab skip, group-precedence, and
  retained-input assertions remain in place.
- The no-handle layout assertion now measures the following row in a
  `MutationObserver` at the visibility commit and two frames later, for opening
  and closing with normal motion preferences. It requires a nonzero displacement,
  no running layout/content animations, and final position within 0.5px of the
  commit position. Chevron rotation is intentionally allowed.
- Existing `use_collapsible` Rust tests verify that controlled requests do not
  change state until the owner applies them and that group-bound notifications
  bypass standalone callbacks.

**Not closure:** group position inheritance remains blocked on the public prop
approval above. Animated layout remains blocked on approval and implementation of
its shared upstream-owned hook/motion/commit infrastructure outside this task's
allowed paths, followed by an approved Collapsible handle API. Pinned appearance
is blocked on reproducible original captures (or a runnable pinned React/StyleX
build) for matching start/end, open/closed, disabled, LTR/RTL and animated-layout
states, with theme, fonts, viewport and device scale recorded. Once provided, a
test must compare port captures to those references; these DOM/computed-style and
geometry assertions do not prove visual parity. No reference images or raster
comparisons are claimed here.

Checks for this assignment: targeted `rustfmt --check`, `node --check`, manifest
JSON parsing, and `git diff --check` only. Cargo, Chrome, SSR execution, the shared
suite, and device/spoken-output checks were not run. Parent closure remains with
the coordinator.

## Collapsible-closure-05 evidence (05–08)

Reviewed saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(including its existing showcase) and `docs/queue-recovery.md` before adding
coverage. The four assigned examples and headless implementation already exist;
no production, showcase, or CSS changes were needed. Re-fetched the four TSX
and `.doc.mjs` templates and component/group/hook from upstream pin
`476a3153417dbf75c565f7df05b0784e94ddd59e`; downloaded Git blob hashes match
the pinned tree. Assigned template hashes (TSX / doc):

- Controlled: `77b339537e9dec0d403864dc65caec3004b58f26` /
  `158ac55dee08831b620f9ece01b5096c294fbb87`.
- FAQ: `15c9161ee1417ec3256a3da3f82c06e90c2c1ef3` /
  `9eb63c24728911cc3f85918e1f046674e0009a4d`.
- Custom Disclosure: `7c39201c603ef1121925fbb4ae009ed0452bbe65` /
  `8fe14c971ea140ce75494560d0019375f7ea7d94`.
- Multiple Mode: `667b38759852cdc8dbe871d0cde47ff00a76377b` /
  `e131c1baaa1df4de628cef25f667e946afd1b06f`.

The new executable `collapsible_closure` browser suite extends existing
`collapsible` coverage against the actual showcase:

- **05:** `expectStep` checks selection, linked panel visibility, indicator, and
  boundary disabled state after Previous/Next, direct selection, boundary clicks,
  and a rejected request to clear the current step.
- **06:** all four FAQ questions must use body-semibold, share answer size,
  receive balanced trigger/content spacing from the group, and have first-row
  border suppression followed by token-width solid dividers. A temporary probe
  resolves the rem spacing token to computed pixels before comparison. Selecting
  Cancel exposes the export link; clicking again closes all rows.
- **07:** two full custom-hook hide/show cycles check labels, expanded state,
  stable controls ID, conditional region removal/recreation and its role/name,
  without any Collapsible wrapper. Existing `use_collapsible` Rust tests cover
  headless ownership and notifications; no duplicate Rust fixtures were added.
- **08:** three direct Cards each contain exactly one disclosure. State checks
  open all three, independently close each to reach none, then reopen two;
  every step checks linked panel visibility as well as expanded state.

[Manifest](closure-evidence/Collapsible-closure-05.json) declares `collapsible`
and `use_collapsible` Rust suites, and `collapsible` / `collapsible_closure`
browser suites for coordinator execution. Run the new browser script with the
same target harness and `SHOWCASE_URL` as the existing suite.

**BLOCKED for pinned appearance of 05–08:** supply reproducible captures or a
runnable React/StyleX reference build at the pin for these four templates,
including initial and exercised open states, with theme, fonts, viewport, device
scale and capture procedure recorded. Then capture matching port output and add
a test that actually compares those images. No such reference captures or visual
comparison is present; DOM, geometry and computed-style checks do not establish
visual parity. No manual device or spoken-output checks are claimed.

Checks performed here: `node --check tests/collapsible_closure.browser.mjs`,
manifest JSON parsing, source blob hash comparison, and `git diff --check`.
Cargo, Chrome, SSR execution and shared suites were deliberately not run per
assignment instructions. Parent closure remains with the coordinator.

## Collapsible-closure-09 evidence (09–11)

Reviewed saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`,
its existing showcase, and `docs/queue-recovery.md` before extending coverage.
The three arrangements already exist; no production, showcase, or CSS changes
were needed. Read the pinned component and all three TSX/doc pairs at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Re-fetched the template sources
and verified their Git blob hashes against the pinned tree (TSX / doc):

- CollapsibleShowcase: `2379a3ab3315265c94347215796ab119a5fd821a` /
  `ff4c4926276412b115f726a89cc135968e70df1b`.
- CollapsibleSingleAccordion: `8075024a58214d8484471cd5bd50831adced13d6` /
  `c5cb5a629986befd64e763f9eb709c30ce9b630c`.
- CollapsibleWithoutCard: `6d87a026521bd2380c75bb1db648d27c5854ae38` /
  `fadad084b24e2b4509d0081975441eb6a3f7aca0`.

Extended the existing executable `collapsible_closure` browser suite against the
actual showcase, rather than recreating the examples in a separate fixture:

- **09:** asserts one Card, three named body-semibold peers, Notifications
  initially open with two paragraphs, exclusive selection of each row and
  clear-to-none. `expectStates` checks every linked panel's hidden state.
- **10:** asserts General initially open, exactly one disclosure in each of three
  Sections, plain heading labels using computed large-size/semibold tokens,
  exclusive switching through all Sections and clearing the selected Section.
- **11:** asserts direct row/divider/row/divider/row order without Cards or group
  chrome, all three standalone rows initially open and independent through
  close/reopen cycles, body-semibold peer labels, and supporting metadata
  immediately after and geometrically below each answer at a smaller text size.
  Also checks all three metadata strings and inline `main` code.

[Manifest](closure-evidence/Collapsible-closure-09.json) declares existing
`collapsible` and `collapsible_group` Rust suites and the extended
`collapsible_closure` browser suite for coordinator execution. Existing Rust
assertions include `standalone_value_without_a_group_keeps_the_default_open_and_enabled`
and `catalog_arrangements_render_cards_and_three_independent_density_groups`.
Run the browser suite with the same CDP harness and `SHOWCASE_URL` as before.

**BLOCKED for pinned appearance of 09–11:** provide reproducible original
captures or a runnable pinned React/StyleX reference build for these three
arrangements, including initial and exercised open states, with theme, fonts,
viewport, device scale and capture procedure recorded. Then capture matching
port output and add an actual reference-versus-port image-comparison test.
No reference captures or raster comparison exist here; DOM, computed-style and
geometry checks are not visual parity evidence. No manual device or spoken
output checks are claimed.

Checks: JavaScript syntax, manifest JSON parsing, pinned template blob hashes,
and whitespace only. Cargo, Chrome, SSR execution and shared suites were not
run per assignment instructions. Parent closure remains with the coordinator.
