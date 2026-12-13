# useMenuPress port

Compared against Astryx [`useMenuPress.ts`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useMenuPress.ts), `menuPressGesture.ts`, the hook docs and upstream test cases at `476a3153417dbf75c565f7df05b0784e94ddd59e`. The upstream docs have no standalone named visual variants. `examples/showcase/use_menu_press.rs` demonstrates the custom menu and listbox use cases they describe.

## Implemented in the standalone hook

- **01–02, 05, 10:** `UseMenuPressOptions::new` takes the enabled-row selector. The required `menu_props()` spread binds the mounted menu ref and renders `data-astryx-menu-press`; `trigger_props()` optionally binds the trigger ref. Native handlers attach at mount rather than in server markup. The open callback receives mouse/touch/pen and returns whether the menu opened. Guard trigger clicks with `is_trigger_click_from_press()` and call `cancel()` when closing externally. `is_enabled` defaults to true.
- **03–04:** Mouse opens on down. Touch/pen opens on down when not in a scroll view, or after the 150 ms content-touch delay when in one, unless explicitly overridden. Movement beyond the trigger drift allowance and browser scroll/cancel end a pending hold. An early tap uses the ordinary trigger click. The default touch/pen opening gesture must travel 10 px from the first post-open movement sample before it can pick. With an explicit delay, the opening release instead uses the upstream settle rule (enter the menu on movement or wait 300 ms after opening); mouse uses that rule too.
- **06–09, 11:** Coordinates and `pointerId`, not pointer capture's event target, determine the hit row. Default highlight focuses the row (or the root over non-rows) without scrolling. The custom callback can update `aria-activedescendant` instead. Release can activate a different row than the origin, carrying the release's button and modifiers. A tracked mouse release outside the menu and trigger dismisses; a touch/pen release there does not. The overflowing root, or `get_scroller`'s override, edge-scrolls and rechecks the row under the held pointer. The short-lived browser click/touchend guard prevents a duplicate action and leaves non-press clicks alone. Use `is_menu_press_activation()` synchronously to recognize a model activation; its click detail is also zero.
- **12 (custom surfaces):** The examples declare `pinch-zoom` on the fitting menu and `pan-y pinch-zoom` with contained overscroll on the scrolling listbox. The hook does not emulate scrolling or pinch zoom for touches that start in the menu; `pointercancel` and a second pointer end tracking. Authors choose the `touch-action` for their surfaces.

## Verification only (not run)

- `tests/use_menu_press.rs`: SSR marker and inert browser methods, option defaults, example roles, accessible relationships and touch-action declarations.
- `tests/use_menu_press.browser.mjs`: mouse open/drag and trigger click guard, default focus and `preventScroll`, non-row highlight clearing, pointer identity and release modifiers, touch-end click suppression and outside release rules, pen/contextmenu and 10 px handoff, scroller/default and explicit delays, early tap, custom listbox highlight and activation, disabled/canceled gestures, root and custom edge scrolling, and native touch pan. Set `MENU_PRESS_SHOWCASE_URL` to additionally exercise real Rust/Wasm bindings in the registered showcase.
- Manual checks remain open for physical finger/pen handoff and scroll-vs-press, two-finger page pinch over both fitting and scrolling surfaces, focus-visible in WebKit/Firefox, keyboard and screen-reader use of both examples, and their visual review. No browser or Rust build was started in this worktree.

## Closure assignment `useMenuPress-closure-01` (01–04)

Reviewed the current Rust bindings and browser controller against upstream
`useMenuPress.ts` and `menuPressGesture.ts` at the pin above. The assigned behavior
already exists; no production changes were needed. Reviewed recovery notes and
saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: that commit only changes the
Stack Toast queue verifier, not this hook, so no recovery patch was reapplied.

Extended `tests/use_menu_press.browser.mjs` to re-highlight an enabled row before
**each** heading/divider/disabled-row clearing assertion. Added a touch/pen ×
scrolling/non-scrolling × unset/zero/525 ms override matrix comparing the actual
scheduled delay, pre-timer visibility, held-open visibility, callback count and
pointer type. Added explicit-delay early-release click assertions in both scroll
contexts, 9 px versus 10 px highlight/activation comparisons for both pointer
types, and ancestor-scroll cancellation including a late timer callback.
The existing suite checks mouse down/drag, callback-false close and click guarding;
the Rust suite checks required menu bindings/selector defaults without a trigger.

Local checks: `node --check tests/use_menu_press.browser.mjs` and `git diff --check`
passed. Cargo and browser execution are deliberately deferred to the coordinator.
The declared suites are `use_menu_press` (Rust and browser); browser command:
`node tests/use_menu_press.browser.mjs` with the coordinator's CDP target configured.
These are behavioral assertions, not visual parity evidence; no appearance,
physical-device or spoken-output claim is made for this assignment.

## Closure assignment `useMenuPress-closure-05` (05–08)

Reviewed `AGENTS.md`, recovery notes, saved tip
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (queue verifier changes only), and
upstream `useMenuPress.ts` plus `menuPressGesture.ts` fetched from the pinned
`476a3153417dbf75c565f7df05b0784e94ddd59e` raw GitHub URLs. Inspected the Rust
options/bindings and native controller; assigned behavior already exists, so
production code was not changed.

Extended the existing executable browser suite `use_menu_press`:

- For mouse, touch and pen, disabled trigger/menu gestures compare opening,
  activation and dismissal deltas to zero and retain trigger focus. Disabling
  a live enabled gesture prevents release activation.
- Every heading/divider/disabled null-highlight assertion now checks root
  `preventScroll`, alongside existing row `preventScroll` and native pointer
  `:focus-visible` assertions. Custom callbacks run on actual combobox/listbox/
  option roles, assert `aria-activedescendant`, and retain combobox DOM focus
  through native press/release.
- A pointer-type × release-destination matrix compares action count, dismissal
  count and menu visibility for outside, divider, disabled row, trigger and a
  different enabled row. The enabled release row gets exactly one marked click
  with button 2 and the release modifier tuple (including a shift value different
  from pointerdown), not a click on the press origin.

Declared suites: Rust `use_menu_press` and browser `use_menu_press`.
`node --check tests/use_menu_press.browser.mjs`, evidence JSON parsing and
`git diff --check` passed locally; Cargo and browser runtime execution are
reserved for the coordinator. These requirements are behavioral; no visual
parity, physical-device checks or spoken-output claim is made.

## Closure assignment `useMenuPress-closure-09` (09–12)

Read `AGENTS.md`, these port notes, recovery notes and saved tip
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (only Stack Toast queue-verifier
changes). Read upstream `useMenuPress.ts` and `menuPressGesture.ts` downloaded
from the raw GitHub URLs at `476a3153417dbf75c565f7df05b0784e94ddd59e`.
Inspected `src/hooks/use_menu_press/{mod.rs,dom.rs,menu_press.js}` and the
custom examples. Assigned standalone-hook behavior already exists; production
code is unchanged. Native listeners are installed by the mounted props bindings,
not serialized as server event attributes.

Extended executable browser suite `use_menu_press` with:

- Default-root/custom-scroller × top/bottom/center comparisons: an immediate
  signed 6 px step and eight held-pointer interval ticks total signed 54 px,
  at 16 ms intervals; center schedules nothing. Compare the last highlight to
  the actual `elementFromPoint` row after scrolling, assert custom scrolling
  leaves root scrollTop zero, and cancellation clears the timer. Explicit
  null scroller and fitting-root cases assert no interval and no scrolling.
- Off-row events dispatched on an outside node: foreign pointerId move/up do
  nothing, the claimed ID highlights and activates the coordinate-hit row once,
  the stray click is prevented, and a detail-zero ordinary click is unmarked.
  A successful touch activation cancels only its claimed touchend. Existing
  assertions cover trigger pointerdown/open, native click guard, contextmenu,
  marker ownership and ordinary keyboard-style clicks.
- Mouse/touch/pen host-close plus `cancel()` assertions compare action and
  dismissal deltas to zero after late document movement/release.
- Computed fitting/scrolling touch-action comparisons (`pinch-zoom` versus
  `pan-y pinch-zoom`), uncanceled one-/two-touch menu touchmoves, and second
  pointer cancellation. The existing native CDP pan asserts root scrolling
  with no action. These assert browser ownership, not physical-device pinch
  magnification or spoken output.

Declared suites: Rust `use_menu_press` (existing SSR marker, semantics and
surface touch-action assertions) and browser `use_menu_press` (`node
tests/use_menu_press.browser.mjs`, with the coordinator's CDP target). Local
`node --check tests/use_menu_press.browser.mjs` and `git diff --check` passed.
Cargo and browser execution were not run, per assignment; runtime results
remain for the coordinator. No appearance requirement is assigned here and
no DOM assertion is offered as visual parity evidence. Existing component
integration and manual/device limits below remain outside this closure.

## Closure assignment `useMenuPress-closure-13` (13) — BLOCKED

Read `AGENTS.md`, these notes, `docs/queue-recovery.md`, and saved commit
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier only; no hook
patch to recover). Read pinned upstream `packages/core/src/hooks/useMenuPress.ts`
and `useMenuPress.doc.mjs` from raw GitHub at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Its usage description explicitly
names DropdownMenu, ContextMenu, DropdownMenuSubMenu, Selector and the menu
bottom sheet as consumers and recommends direct use only for custom surfaces.
There are no independent hook visual variants in that documentation.

Inspected `src/hooks/use_menu_press/{mod.rs,dom.rs,menu_press.js}`, the custom
showcase and existing focused tests. Searching the current component consumers
for `use_menu_press` / `MenuPressController` finds no shared-hook wiring.
`src/dropdown_menu/dropdown_menu.js` instead owns `pressed`, `onDown`, `onMove`
and release handling; `src/context_menu/context_menu.js` owns `pointerDown`;
`src/dropdown_menu/dropdown_submenus.js` owns submenu interaction. Selector's
`with_options.rs` chooses its own listbox/BottomSheet path. Similar behavior
in these separate controllers does not establish the assigned shared integration.

Existing executable suites remain Rust `use_menu_press` and browser
`use_menu_press`. The Rust assertion
`examples_render_menu_and_listbox_semantics_and_their_touch_action_patterns`
checks two custom hook markers, menu/listbox roles, controls/label relationships,
and fitting/scrolling touch-action declarations. The browser suite compares
release-hit activation, one marked click, suppression of the stray click and
custom combobox `aria-activedescendant` with retained DOM focus. Those tests
cover custom surfaces, not the missing component integrations. No tests were
added that would misrepresent standalone behavior as integration evidence.

Prerequisite: coordinator authorization to edit the consumer files listed below
(and any required shared-hook submenu adaptation), followed by component-level
integration tests. Showcase registration also remains outside this allowlist.
No production code changed. No appearance comparison is claimed: DOM/SSR checks
are not visual parity evidence. No Cargo, Chrome, server, manual device or spoken
output checks were run. Runtime suites are deferred to the coordinator; parent
closure remains open.

## Integration prerequisites

- **13 and 12 on existing components:** The checklist describes upstream integration, not this checkout. The Dioxus dropdown/submenu (including its adaptive menu-sheet path) and context menu already have component-owned gesture code. This port neither duplicates that work inside those components nor replaces it. Shared-hook wiring would require `src/dropdown_menu/component.rs`, `src/dropdown_menu/dropdown_menu.js`, `src/dropdown_menu/dropdown_submenus.js`, `src/context_menu/component.rs`, `src/context_menu/context_menu.js`, `src/selector/with_options.rs`, and `src/selector/selector_runtime.js`. Updating their surface touch-action declarations would require `assets/styles/components/dropdown-menu.css`, `assets/styles/components/modal-and-popover.css`, and `assets/styles/components/selector.css`.
- Registering the two custom examples on the shared showcase page requires `examples/showcase.rs`. The example source is included by the focused SSR test without that registration.
