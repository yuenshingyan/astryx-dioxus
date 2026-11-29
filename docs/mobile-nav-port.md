# MobileNav checkpoint

Source: [Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e), `packages/core/src/MobileNav/` (component, family docs, toggle and touch tests), `Layer/holdEntranceInput.ts` and `Layer/inputHold.ts`, and the four `packages/cli/assets/templates/blocks/components/MobileNav/` templates.

## Implemented

- **01–02:** `Auto` resolves before native `showModal()` using the focused trigger, with a matching `aria-controls` fallback and inline-end as the no-trigger default. Placement is logical in RTL. Width is a caller-supplied pixel value (default 320), capped at 85vw so the backdrop remains reachable on narrow screens.
- **04:** `header_text` is the plain-heading adapter; it also names the dialog and navigation landmark unless `label` is supplied. The existing `header: Element` path overrides the plain heading and can contain arbitrary content. Omitting both leaves only the named close button. Drawer children remain required and unrestricted.
- **06:** The drawer slides in using the theme's duration and easing. On a coarse primary pointer a transparent shield blocks tap and drag hit testing while the entry animates. A press started on the shield cannot activate content after the slide ends. Keyboard and pointer-independent activation stay available. Animation completion, cancellation, the 550 ms safety cap, close, or teardown releases the hold. With reduced motion there is no slide or hold.
- **08–11:** `examples/showcase/mobile_nav.rs` contains Basic Drawer, End Side Drawer, MobileNav, and Without Title previews. The sectioned examples use local links.

## Verification only (existing behavior)

- **03, 05, 07:** Explicit standalone control and AppShell context state, backdrop/Escape/close requests, focus restoration after the native dialog closes, and AppShell's context-only toggle with a persistent desktop SideNav were already implemented. The new browser cases exercise the production AppShell at 767px and 768px as well as standalone drawers.
- `tests/mobile_nav.rs` covers names, heading vs. custom/omitted headers, arbitrary children and width, and controlled vs. contextual state. `tests/mobile_nav.browser.mjs` covers names in the accessibility tree, resolved edges and slide direction, the width cap, examples, dismissal and focus return, coarse touch and drag, keyboard and pointer-independent clicks, reduced motion, and the AppShell breakpoint. The existing Node controller test covers controlled cancel, focus restoration, reopen and teardown.

## Open verification and limits

- Rust/SSR and browser suites were not run in the assignment worktree. The checklist remains open. Device/browser verification (especially iOS touch and focus behavior), manual assistive technology, and visual comparison with the published examples remain open.
- No in-scope implementation blocker. The port does not claim upstream shared layer dismissal ordering, Tab wrapping, scroll lock, or a deferred native close/exit slide. The entry shield is local to this native dialog rather than a shared top-layer input runtime.
