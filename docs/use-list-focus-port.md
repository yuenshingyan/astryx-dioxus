# useListFocus port

Source: Astryx revision `476a3153417dbf75c565f7df05b0784e94ddd59e`, [`hooks/useListFocus.ts`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/hooks/useListFocus.ts) and its English API documentation. This assignment covers the public hook, not `useInternalListFocus` options. It has no stylesheet or design tokens of its own.

## Implementation

- `src/hooks/use_list_focus.rs` exports the options, typed orientation, bindings, and imperative API. Bind `list_ref` to `onmounted`, `handle_key_down` to `onkeydown`, and `handle_focus` to **`onfocusin`** (Dioxus's bubbling focus event). A consumer can instead call `handle_key_down` in its own handler; use `owns_event` before handling Enter, Space, or typeahead. Focus and selection are separate: consumers still own roles, labels, activation and selection.
- `src/hooks/use_list_focus/dom.rs` and `src/hooks/list_focus_dom.js` use the mounted DOM and original key event, so default prevention is synchronous. The hook is inert before mount and in SSR. The roving observer runs only when enabled, gives every target `-1` if none are enabled, and restores caller attributes when targets leave its ownership or the hook is dropped. Invalid item or boundary selectors do not grant ownership to unintended descendants.
- A few observable details follow the checklist rather than source quirks: focusin promotes the newly focused enabled target; the caret guard protects even empty contenteditables; PageUp/PageDown use the inner scroll viewport rather than the outer border box. `focus_item` addresses the clamped slot even if it is ARIA-disabled and can still take focus; first/last only report success when focus lands on an enabled target.
- `examples/showcase/use_list_focus.rs` supplies the vertical dropdown menu, horizontal toolbar with inline editors, horizontal tab strip, paged listbox, and segmented single-tab-stop composite.

## Verification-only / preserved work

- `src/hooks/use_list_focus.js` already serves Toolbar and TabList's private policies. It and both consumers remain unchanged; that script already provides their direction, wrapping, Home/End, and component-specific tab-stop behavior. It is not a parameterized hook or an imperative API. This assignment does not migrate those consumers.
- `tests/use_list_focus.rs` covers public defaults, host behavior before mount, and SSR markup for all five examples. Run `cargo test --locked --test use_list_focus`.
- `tests/use_list_focus.browser.mjs` exercises the production DOM controller against actual Chromium layout: orientation and RTL, wrap and Home/End toggles, nested target ordering and ownership, Escape cancellation/passthrough, clamping and enabled focus results, scroll viewport edges and non-scrolling paging, Tab traversal and roving repair/cleanup, and caret/selection protection. Run `node tests/use_list_focus.browser.mjs` with the coordinator's CDP browser. It does not require a server for the controller cases. Set `USE_LIST_FOCUS_SHOWCASE_URL` to also exercise Dioxus mount, native key cancellation, focusin and Escape focus return after showcase registration.
- Rust/Wasm compilation and both regression suites were not run in the agent worktree. The checklist remains open. After automated verification, manually check keyboard focus visibility and screen-reader roles/announcements, cross-browser (especially Safari/Firefox) native Tab order and paging, and multiline/RTL caret movement with physical keyboard layouts. Compare the examples' readability, focus ring and reflow visually once registered.

## Closure assignment `useListFocus-closure-01`

Reviewed the implementation, saved Git result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(a Stack Toast verification-runner change, not a missing hook patch), and
`docs/queue-recovery.md` (no additional useListFocus recovery listed). Re-read
`packages/core/src/hooks/useListFocus.ts` at the pinned revision above. All four
assigned option behaviors already exist; no production code was changed.

Extended `tests/use_list_focus.browser.mjs` with an orientation × LTR/RTL matrix,
both wrapping endpoints, disabled first/last Home/End targets, both disabled paging
keys, mirrored PageUp scroll-position assertions, unmanaged tabindex mutation
observation, and roving re-enable/arrow/removal repair assertions. Evidence mapping:
`docs/closure-evidence/useListFocus-closure-01.json`. Executable coordinator suites
are `cargo test --locked --test use_list_focus` and
`node tests/use_list_focus.browser.mjs`; no showcase URL is required for these
controller assertions.

Only JavaScript syntax, JSON parsing, and diff whitespace checks were run for this
closure. Cargo and browser execution are deliberately deferred to the coordinator.
No visual parity, device, or spoken-output claim is made: these four requirements
are behavioral options of an unstyled hook, not a pinned appearance assignment.
Parent closure and the existing integration limitation below remain coordinator-owned.

## Closure assignment `useListFocus-closure-05`

Reviewed `AGENTS.md`, these port notes, `docs/queue-recovery.md`, and the full
pinned upstream `packages/core/src/hooks/useListFocus.ts` at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` changes Stack Toast's verification
runner, not this hook; recovery notes contain no additional hook patch.
Requirements 05–08 already exist in the Rust bindings and DOM controller, so
production code is unchanged.

Extended `tests/use_list_focus.browser.mjs` with input/textarea × LTR/RTL × four
arrows assertions for interior carets, backward selections, Shift selection at
boundaries and boundary travel; all arrows in empty/nonempty contenteditables
and descendant targets; omitted caret-guard navigation; default menuitem selector
with and without nested boundaries; two-item submenu navigation without parent
interference; Escape callback versus enclosing dismissal; and synchronous
focusin roving synchronization versus the unmanaged no-op. Synthetic key events
assert cancellation/focus/selection preservation; the existing native input
ArrowRight assertion checks actual browser caret movement. Neither claims
physical-device behavior or spoken output.

Evidence: `docs/closure-evidence/useListFocus-closure-05.json`. Coordinator suites:
`cargo test --locked --test use_list_focus` and
`node tests/use_list_focus.browser.mjs`. The Rust suite checks defaults and SSR
attachment of all three bindings; the browser suite executes the production DOM
controller without needing a showcase server. Cargo and browser execution are
explicitly deferred to the coordinator; only syntax, JSON and diff checks were
run here. The optional Dioxus/Wasm showcase bridge retains the registration
prerequisite below. No visual comparison is claimed or required for these
behavior-only requirements of an unstyled hook. Parent closure remains with the
coordinator.

## Closure assignment `useListFocus-closure-09`

Reviewed `AGENTS.md`, these notes, `docs/queue-recovery.md`, saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast runner only), and the full
upstream `packages/core/src/hooks/useListFocus.ts` fetched from revision
`476a3153417dbf75c565f7df05b0784e94ddd59e`. No hook recovery is listed. Requirements
09–10 already exist; production code and the five showcase examples are unchanged.

Extended `tests/use_list_focus.browser.mjs` with
`imperative_focus_and_live_own_level_order`: extreme clamping without skipping,
actual enabled-focus success/failure, empty lists, disabled matches and live
own-level DOM reordering. Existing nested consumer assertions verify Enter,
Space and typeahead ownership. Added `composite_patterns_preserve_consumer_state`
for all five pattern configurations: arrow focus does not activate or change
consumer selection, roving patterns retain one stop, and the inline-editor
horizontal toolbar defers interior caret movement but navigates at the boundary.
The existing Rust `examples_render_their_named_patterns_and_accessible_roles`
assertion renders the actual showcase components, not the controller fixtures.

Evidence mapping: `docs/closure-evidence/useListFocus-closure-09.json`. Executable
coordinator suites: `cargo test --locked --test use_list_focus` and
`node tests/use_list_focus.browser.mjs` (controller cases need CDP, no server).
Only JavaScript syntax, JSON parsing and diff whitespace checks were run locally;
Cargo and browser execution are deferred as requested. No visual, manual-device,
or spoken-output claim is made for this unstyled hook's behavioral requirements.
The shared-showcase integration prerequisite below remains unchanged and is not
claimed verified by the controller fixtures. Parent closure is coordinator-owned.

### Closure 09 integration-check repair

The coordinator's check at `3a05e8fe561babf3f2e20b9441173f349c189ce1`
reported `[-1,-1]` instead of `[-1,0,-1]` in
`composite_patterns_preserve_consumer_state`. The test's `tabs` helper queried
only buttons, omitting the focused input. The helper now accepts a selector;
both inline-toolbar assertions explicitly query `button,input`, matching the
controller's target selector and checking all three tab stops in DOM order.
Other button-only fixtures keep their existing default. Production code is
unchanged. JavaScript syntax, selector-helper regression (without a browser),
JSON parsing and whitespace checks were run locally; Cargo and browser reruns
remain coordinator-owned and were not run here.

## Blocked integration

`examples/showcase.rs` is outside the assignment. It must declare `#[path = "showcase/use_list_focus.rs"] mod use_list_focus;`, import `use_list_focus::UseListFocusExamples`, and render `UseListFocusExamples {}` in the shared showcase. Until then, the examples are covered by the focused SSR fixture but are not reachable from the shared showcase, and the optional browser bridge check cannot be run there.
