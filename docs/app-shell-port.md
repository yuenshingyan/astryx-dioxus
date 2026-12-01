# AppShell port

AppShell composes the existing Layout, LayoutHeader, and LayoutContent. The desktop shell accepts top navigation, side navigation, and a banner. A native skip link targets the focusable main landmark. Fill mode constrains scrolling to the main content; auto mode lets content grow.

Pinned sources at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `AppShell/AppShell.tsx` (`f8ae9cb26415e6dbd6969625cc5b81683d05774a`), its spec (`faccadbd7c0646639f36d92e6fe4cc858de58793`), and the adapted showcase (`4ab643229517320ac8fd1915beb3013d81e18555`). The preview uses local links and a bounded desktop frame.

At the desktop checkpoint, all five Rust checks and four Chrome suites passed. SSR verified distinct skip-link targets and landmark placement. Chrome verified keyboard focus on main and independent scrolling in fill mode. Those results do not cover the follow-up below.

## Layout-root inset reset (FR18)

AppShell applies Layout’s reset on its outer element, before the inner Layout can bleed into ancestor padding. The reset clears inherited Section padding propagation but leaves theme tokens intact. Its declarations match the pinned `Layout/layoutReset.ts` and `Layout/overlayPaddingReset.stylex.ts` (blobs `145cc5ba4a5d94380466c1ab6030664845b9bf6d` and `7c4acbe00d29e9f6e7bc31e6f9fc4878b517e179`).

`tests/app_shell.rs` checks root placement; the focused Cargo run stopped before executing tests because the filesystem ran out of space while writing the crate archive. For renderer verification, run `SHOWCASE_URL=<showcase URL> node tests/app_shell.browser.mjs` against the integrator’s showcase. The new case checks zero inner Layout bleed, the nested Section’s 16px default and 20px theme override, and a sibling Section that still inherits 24px. This case has not been run in a browser.

## Responsive and layout follow-up

Compared against the English AppShell API, `AppShell.tsx`, `observeMainOverflow.ts`, `scrollKeyboardDelegation.ts`, `themeAdaptations.ts`, and all seven AppShell catalog templates at the pinned revision above.

- Layout still owns the content scroller and the spacing scale (`0`, `0.5`, `1`, `1.5`, `2`, `3`, `4`, `5`, `6`, `8`, `10`). Section draws header and inline rail dividers. Elevated paints a surface on a wash backdrop, rounding only the logical top-start corner when both desktop nav slots are present. In `Auto`, the header and inline rail are sticky; the rail offset follows header size, including when the banner is dismissed.
- `AppShellMobileNav::Auto` (the default) derives a drawer from the nav slots. `Disabled` turns off the generated drawer and toggle; as at the pin, the inline rail still leaves the layout below the breakpoint. `Custom(element)` renders a caller-owned drawer independently of the breakpoint, without a generated toggle. `Config` supports a caller-controlled open state and change callback, suppression of the automatic toggle, and replacement content. `AppShellMobileContent::Children` wraps raw content in the default dialog; `Drawer` supplies a replacement such as a context-driven `MobileNav`. A custom trigger can read the existing `use_app_shell_mobile` state and wire `mobile_nav_id` to `aria-controls`.
- The skip link targets and explicitly focuses the main landmark; AppShell supplies no heading. TopNav and SideNav own their accessible names. Main joins the tab order only for fill-mode overflow; forward Tab can delegate to the first plain native link/button, not past an earlier tabbable form control or into a nested scroller. The reused native `MobileNav` owns modal focus containment and restores the opener when closed.
- The application owns the viewport meta tag: set `width=device-width, initial-scale=1, viewport-fit=cover` to let the header paint into the phone's top and side insets. AppShell adds the bottom inset to main without publishing it as bleedable content padding. In landscape, the app must add side insets to its main content or inline SideNav as needed. With no header, the app also owns the top inset.
- `examples/showcase/app_shell.rs` already contained all seven named arrangements (AppShell:10–16). The custom trigger now exercises the controlled `is_open`/`on_open_change` path; the supplemental Workspace example exercises native Tab delegation and a responsive mega menu. The previews use local destinations, a local product mark, text-only rail destinations, and caller-supplied `h1` elements.
- The generated drawer now supplies the existing TopNav drawer render mode to its TopNav slot. Mega menus become inline disclosures there rather than desktop popovers; the compact header supplies the mobile-bar mode. The TopNav lanes stack in the drawer with a divider before SideNav when both supply destinations. A shell also starts with its own sticky header offset, so a headerless nested shell does not inherit an outer shell's measurement.

### Remaining requirements and verification

**Verification only (not yet run)**

- **AppShell:01–03, :07–08:** SSR cases cover defaults, section dividers, fractional padding, distinct skip targets, and named landmarks. The browser suite covers the skip target, fill scrolling, forward/reverse Tab delegation, Section insets, modal containment/restoration, and the dismissible banner. Still compare all four paints and the logical corner in light/dark and RTL, both heights (including sticky offsets after banner dismissal), the complete padding scale, changes in overflow, the live landmark tree, and pointer/backdrop dismissal across browsers.
- **AppShell:05–06:** SSR cases cover disabled/custom modes, configured content, the mobile hint and the `None` override. The browser suite exercises `md` at 767 and 768 CSS px, the generated mega-menu drawer, and the controlled custom trigger. The other built-in breakpoints (640/1024/1280/1536 CSS px) and server-to-client correction still need live verification.
- **AppShell:09:** Check nonzero top/side/bottom insets on a physical phone in portrait and landscape. The host document must set `viewport-fit=cover`; the CSS does not add landscape side padding to main or the inline rail.
- **AppShell:10–16:** Compare the seven local examples to the pinned originals in a live browser. The rail icon artwork is not reproduced.

**Blocked outside the assignment**

- **AppShell:04–08:** Full upstream slot ownership and SideNav collapse/render modes require `src/top_nav/component.rs` and `src/side_nav/component.rs` to render their own mobile layouts. The shell currently reuses slot elements and applies CSS to the standard lanes; exact arbitrary heading/footer composition and upstream subtree lifecycle are not reproduced. Use configured content or a caller-owned drawer when that distinction matters.
- **AppShell:06:** Upstream Theme-defined breakpoint overrides require resolved breakpoint metadata from `src/theme/component.rs`; the built-in breakpoint choices do not depend on it.
- **AppShell:09:** Setting `viewport-fit=cover` for the shared showcase belongs to its document root in `examples/showcase.rs`, not to the embedded AppShell.

Checked targeted Rust formatting, browser test syntax, and the Git diff. No Rust build, browser run, or stylesheet bundle regeneration was performed; those are delegated to the coordinator.
