# useClickableContainer port

## Sources and recovery

Reviewed pinned Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`:
- `packages/core/src/hooks/useClickableContainer.ts`
- `packages/core/src/hooks/useClickableContainer.doc.mjs`
- `apps/storybook/stories/PressableSurfaceRecipe.stories.tsx`

Reviewed saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (a Stack Toast queue-verifier change, not this hook), recovery notes, and saved tip `5db48c01` with its implementation ancestors `ab70b07b` and `98d457a8`. The current baseline contained only the private native event adapter, not the public hook or saved recipe/tests. Recovered those files without replacing the shared press controller. Registered and mounted `UseClickableContainerExamples` in `examples/showcase.rs` before any browser diagnosis.

## Contract and focused assertions

- **01:** `UseClickableContainerOptions::new` requires the surface ref and defaults to enabled. Bind the returned `on_mounted` and all three event handlers on that surface. Optional primary control uses `ClickableContainerRef::mount`. The callback precedes navigation and can cancel it; with neither callback nor href, activation delegates to the control. `options_start_enabled_without_an_action_destination_or_delegate` asserts defaults. The `use_clickable_container.browser` suite asserts action counts, current-tab href/hash, `_blank` open arguments, proxy modifiers/counts, disabled proxy counts, independent-control counts, and disabled href suppression of normal/middle/Ctrl/Cmd navigation.
- **02:** The shared native adapter already provided nested-target, scoped-selection and navigation rules; recovery reuses it. Browser assertions verify nested link/button isolation, inside selection veto, outside selection allowance, middle-click veto for selected/nested content, and exact `window.open` arguments for middle/Ctrl/Cmd/target navigation. Proxy leaf activation runs in a microtask to avoid reentering Dioxus's event callback; new-tab opens remain synchronous. Other named targets should also be set on the delegated native anchor, matching upstream's navigation behavior.
- **03:** Pointer binding cancels an existing shared controller press for nested touch hits except the primary control; it installs no controller itself. Browser assertions check same-element touch `backgroundImage`, nested-touch removal of `data-astryx-press`, unchanged nested-mouse CSS active tint, and preservation of a caller-owned press attribute without feedback. The no-feedback proxy also tests nested controls and selection veto.
- **04:** Both headless recipes use the existing public `use_press_feedback` hook, shared `INTERACTION_OVERLAY_CSS` background-color class, a named native button/link inside `VisuallyHidden`, and same-element focus-within outline using shared focus tokens. Container marker and primary-action marker preserve the existing controller's container rules. SSR assertions verify native names/types, no surface role/tab stop, and same-element press/overlay markers. Browser assertions verify Tab focus, native Enter activation and outline width. `proxy_recipe_does_not_opt_into_press_feedback` asserts the alternative fixture has no press registration. Use `ClickableCard`/`SelectableCard` for standard cards; a single interactive element uses a native button/anchor.

## Requirement 05: headless API and recipe reference

Verification-only: the public hook already owns no finite UI style variants or
named inline/template metadata. The pinned `useClickableContainer.doc.mjs`
exports `docs` and `docsDense` with options, returned handlers and usage guidance,
not hook-owned named examples/templates. Both usage blocks explicitly direct
callers to `Core/Hooks/useClickableContainer`; the separately owned Storybook
recipe supplies its own surface styles and two named stories. Its CLI project-card
composition is not hook-owned template metadata. The Rust API likewise exposes
refs/options/event bindings rather than a visual component or variant catalogue.

`bare_hook_bindings_leave_markup_and_presentation_caller_owned` attaches all
returned bindings and compares the complete SSR output with
`<div>Caller content</div>`: no injected stylesheet, class, inline style, wrapper
or control. `public_usage_documentation_points_to_the_full_upstream_story_recipe`
asserts that the public hook's own rustdoc says it has no visual styles and
explicitly references the exact story for the full press-feedback/overlay/focus
recipe. These are API/documentation assertions, not visual-parity evidence.
Existing `use_clickable_container` and `use_clickable_container.browser` suites
remain executable; showcase registration and mounting were verified in
`examples/showcase.rs` before any browser diagnosis (none was performed here).

Local checks for 05 are recorded in its closure evidence. Cargo, Chrome, shared
suites and new Rust test execution are deferred to the coordinator as requested.
Requirement 05 needs no pinned appearance comparison because it supplies no own
UI styles; the separate recipe appearance blockers below are unchanged and do
not claim parent closure.

## Verification status and blockers

The coordinator's repair report at integration checkpoint `4fd7d21` passed all three focused Rust tests, then stopped at the initial browser assertion (`outlineWidth`: actual 3, expected 0), before interaction assertions. The repair changes only the test: blur inherited autofocus, assert the quote is not `:focus-within` and has `outlineStyle === 'none'`, then assert both recipes' keyboard-focus outlines have positive width and match the shared width/style tokens. A width alone does not establish whether an outline paints. No production behavior was changed. The repaired suite still needs coordinator execution.

The next coordinator report at integration checkpoint `401fa4e756a387867b5d20ba2b4d2cdbfe3df781` again passed all three Rust tests and passed the repaired outline assertions, then timed out waiting for `Jumped 1×` after Enter. The CDP key helper sent key identity without the Enter character. It now includes `text: '\r'` only on Enter keydown, as the existing native-control suites do (`app_shell`, `banner`, `aspect_ratio`). Tab and keyup payloads remain unchanged. The existing jump-count and link-hash assertions still require actual native activation; no production code changed and no click substitute or retry was added. Browser execution of this repair remains deferred to the coordinator.

Local repair checks: `node --check tests/use_clickable_container.browser.mjs`, a Node-only recording stub asserting the actual helper's exact Enter/Tab CDP payloads (including no character on keyup), JSON evidence parsing, and `git diff --check`. Cargo and browser execution are deliberately deferred to the coordinator; no Chrome, background service, physical-device or assistive-technology checks were performed. Declared executable suites: `use_clickable_container` (Rust integration tests) and `use_clickable_container.browser` (existing CDP harness).

BLOCKED: pinned appearance parity for 04 (and paint parity beyond the behavioral assertions in 03) requires reproducible captures of the pinned upstream recipes and the port at matching viewport, theme, fonts, focus/hover/active/touch-release states, plus an executable image comparison. No such reference captures are available in this worktree; computed-style/DOM assertions do not prove visual parity. No visual closure is claimed. Parent closure belongs to the coordinator.
