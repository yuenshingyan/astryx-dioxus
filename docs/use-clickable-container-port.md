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

## Verification status and blockers

The coordinator's repair report at integration checkpoint `4fd7d21` passed all three focused Rust tests, then stopped at the initial browser assertion (`outlineWidth`: actual 3, expected 0), before interaction assertions. The repair changes only the test: blur inherited autofocus, assert the quote is not `:focus-within` and has `outlineStyle === 'none'`, then assert both recipes' keyboard-focus outlines have positive width and match the shared width/style tokens. A width alone does not establish whether an outline paints. No production behavior was changed. The repaired suite still needs coordinator execution.

Local repair checks: `node --check tests/use_clickable_container.browser.mjs`, JSON evidence parsing, and `git diff --check`. Cargo and browser execution are deliberately deferred to the coordinator; no Chrome, background service, physical-device or assistive-technology checks were performed. Declared executable suites: `use_clickable_container` (Rust integration tests) and `use_clickable_container.browser` (existing CDP harness).

BLOCKED: pinned appearance parity for 04 (and paint parity beyond the behavioral assertions in 03) requires reproducible captures of the pinned upstream recipes and the port at matching viewport, theme, fonts, focus/hover/active/touch-release states, plus an executable image comparison. No such reference captures are available in this worktree; computed-style/DOM assertions do not prove visual parity. No visual closure is claimed. Parent closure belongs to the coordinator.
