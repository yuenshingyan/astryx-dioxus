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
- `examples/showcase/app_shell.rs` contains Content Only, Custom Mobile Trigger, App Shell, Side Nav Only, Top Nav Only, Top Nav with Side Nav, and With Banner. The embedded previews use local destinations, a local product mark, text-only rail destinations, and caller-supplied `h1` elements.

### Remaining requirements and verification

- **AppShell:06:** The built-in breakpoints are 640/768/1024/1280/1536 CSS pixels, with a strict `<` query; `None` bypasses the query and SSR hint. Theme-specific breakpoint overrides are not implemented: the Rust Theme exposes stylesheet scopes but no resolved breakpoint metadata. Verify each equality boundary, the first server/client render, and controlled/uncontrolled interactions.
- **AppShell:04–08:** The automatic drawer reuses slot elements in the existing MobileNav rather than using upstream TopNav/SideNav render-mode contexts (not available in these ports). CSS presents the normal navigation lanes and standard heading/footer slots; arbitrary custom headings, menu-to-drawer transformation, and matching the upstream subtree lifecycle remain open. Use configured content or a caller-owned drawer when you need a different mobile arrangement. Check landmark names/count and focus order in the live browser; verify skip focus, overflow transitions, first-target forward/reverse Tab, and focus containment/restoration for keyboard, pointer, Escape, and backdrop dismissal.
- **AppShell:01–03 and :09:** Verify the four variant paints/dividers and logical corner in light/dark and RTL, both height modes (including sticky offsets after banner dismissal), all padding steps and Section bleed, and nonzero top/side/bottom safe-area geometry on a phone with `viewport-fit=cover`, including landscape.
- **AppShell:10–16:** All seven named arrangements have local showcase implementations. The live comparisons with the pinned originals remain open; the rail icon artwork is not reproduced.

No Cargo builds or browsers were run for the follow-up.
