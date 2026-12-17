# Top Nav Menu bounded recovery — publication blocked

Compared with Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`:
`TopNav/TopNavMenu.tsx`, its English API, TopNav context/navigation policy,
`hooks/useMenuHover.ts`, shared tokens/reset, and both named CLI templates.
Pinned template/palette files were checked against GitHub blob metadata.
The actual Heroicons React 2.2.0 package was inspected separately from its
optimized SVG files. License attribution remains in THIRD_PARTY_NOTICES.md.

## Recovered implementation

- The current component already rendered the desktop trigger, rich item arrays
  and both named examples. No replacement component or new API was introduced.
- The existing shared NavHeadingMenu engine dispatches a synthetic MouseEvent
  during pointer-up capture. The old TopNavMenu controller misclassified a mouse
  pick as keyboard activation and closed the menu. The compiled baseline failed
  `mouse selection leaves the menu open`. Recovered controller
  `7d363b1f4cbab0c0b196f51c361c6c158c6f15fb` tracks the active pointer through that
  synthetic click, clears it on release/cancel, removes its listeners on disposal,
  and requests dismissal rather than reopening on Tab. The recovered controller
  is byte-equal to that saved source.
- The existing semantic Icon path supplies the inherited-em chevron. Scoped
  TopNavMenu trigger, popup and row styles were recovered from `0d9887db4` under
  their existing stylesheet owner. TopNavMegaMenu's prior rules remain separate.
- Named templates now use their actual Heroicons artwork. The React Cog has two
  paths, unlike its merged optimized SVG. The private showcase helper preserves
  the React structure. Local fragment destinations and the separate Status action
  sample remain caller-owned adaptations.
- Shared Core/Neutral popover surface tokens and exact Core neutral token values
  are supplied under the theme owner. Scoped navigation box sizing follows the
  pinned reset. The bundle is regenerated; cascade order and dependencies are
  unchanged.

## Existing public contract

The existing `should_keep_open=true` corresponds to upstream
`hasCloseOnSelect=false`. Keyboard/finger/pen selection otherwise closes and
restores trigger focus; mouse selection keeps the menu open. The default hover
show/hide gates remain 150/200ms. Rejected shared-Link destinations remain visible,
disabled and without navigation. No finite appearance variant was added.

## Remaining verification

The compiled main browser suite passes after recovery, including both named
examples, rich rows, native keyboard/mouse/touch/pen input, hover timing/handoff,
rejected destinations, keep-open result updates, and native Tab exit. A separate
deterministic controller test exercises timer and synthetic-click boundaries.
These simulations are not physical-device evidence.

The recovered Basic and Showcase comparisons retain their original decoded-RGBA
comparators, dimensions and budgets. The Basic comparator permits exact alpha,
one RGB rounding step, and only its existing eight icon-corner pixels at up to
12 RGB steps. The Showcase independently retains its existing selected-Home
corner allowance. **That allowance was not copied into Basic.**

The saved Basic reference contained `.992` instead of `.991` in one Cog path.
Diagnostics compared actual path data with the pinned React package and SVG
source. The reference coordinate was corrected to the source value; its original
Git blob and failing logs remain preserved. No comparator or tolerance changed.

The Basic comparison still fails **20 Core-dark/open pixels at the selected Home
corners**, starting at `(113,8)`, expected `[38,38,41,255]`, actual
`[40,40,43,255]`. Home bounds, colors and computed paint styles match. The cause
is not established. Matching capture contexts, box-sizing and zero-motion
experiments did not resolve it. Unhelpful capture-context/motion experiments were
removed. The strict failure remains a publication blocker.

The Showcase comparison passes its existing six Core light/dark closed,
hover-open and row-hover frames. Its capture explicitly removes the Search focus
ring left by the preceding native Tab test; the reference represents unfocused
hover states. Neither static replay is independently executed upstream React.

## Publication and scope limits

- **No canonical requirement is checked by this task. Inventory stays 214/261.**
- Bounded work is preserved in draft PR [#502](https://github.com/yuenshingyan/astryx-dioxus/pull/502),
  head `115b80f888f272a4989ef76e35fb3a6598251b84`. The isolated candidate reproduces
  the same 20-pixel failure. Do not merge or advance the inventory while the
  required Basic comparison fails.
- Do not increase Basic's pixel allowance or remove assertions without approval.
  The full migration parent remains unchecked.
- Delay customization, complete mobile drawer integration, safe-triangle and
  full shared-layer/focus fidelity are not claimed. Process-local scope IDs are
  not hydration or cross-bundle identity proof.
- DOM/AX names and announcement writes are not spoken-output evidence. Real
  devices, cross-engine behavior and independent original paint remain open.
- Unrelated Layer/private research work is excluded from publication. Historical
  failed TopNavMenu assignments and saved recovery commits remain unchanged.
- Existing ButtonGroup half-gap and ProgressBar idle-layout failures remain
  unresolved and were not rerun here.
