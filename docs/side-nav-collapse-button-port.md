# SideNavCollapseButton checkpoint

`src/side_nav/side_nav_collapse_button.rs` implements the controlled form: it requests the opposite state, unless a caller click handler cancels with `prevent_default()`. It delegates sizing and native activation to the ghost Button, hides in an AppShell mobile scope, and resolves both default action names through the existing internationalization provider. The explicit label and replacement glyph remain caller-owned. Without a state source it renders nothing.

Compared with Meta Astryx [`476a3153417dbf75c565f7df05b0784e94ddd59e`](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e): verified Git blob hashes against the pinned tree for `SideNavCollapseButton.tsx`, its API doc and spec, `SideNav.tsx`, `SideNavCollapseContext.ts`, and both templates' implementations and metadata. The Basic and Showcase examples now compose actual SideNav footers and SideNavItem links with the original Home/Folder SVG artwork. Showcase adds Workspace and Main; both inherit the footer's small size and keep the Home item selected. Collapse state and collapsed presentation are demo-owned for now; the example's single manual footer control does not demonstrate `hasButton: false` because Rust SideNav has no built-in toggle yet.

## Verification and remaining work

Focused SSR checks verify both template compositions, the inherited small size, medium fallback, explicit large override, localized names in both states, caller label and glyph, and mobile/missing-state suppression. Formatting and stylesheet bundle checks pass. The WASM showcase check timed out without a result. The existing Chrome script was not rerun after changing the examples; live keyboard/focus/RTL, runtime template collapse, published visual parity, and manual assistive technology checks are not claimed for this revision.

Full parity still needs SideNav-owned collapse context and rail state (including shared inside/outside controlled config, uncontrolled default, built-in button suppression and label settings), the deprecated imperative handle, and focus-target registration/handoff. The API doc promises visible text plus chevron and says `children` replaces the label, but the pinned implementation and spec unconditionally render an icon-only button and use `children` to replace only the glyph. The Rust port preserves that behavior until the conflict is resolved. Reduced-motion rotation switches immediately as in the pinned implementation; the spec's touch cross-fade within 200 ms remains open.

```sh
SHOWCASE_URL=http://127.0.0.1:8152 node tests/side_nav_collapse_button.browser.mjs
```
