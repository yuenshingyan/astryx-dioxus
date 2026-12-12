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

## AppShell-closure-05 evidence follow-up

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md`. The pinned AppShell source and spec were available
locally; their Git blob hashes match `f8ae9cb26415e6dbd6969625cc5b81683d05774a`
and `faccadbd7c0646639f36d92e6fe4cc858de58793` above. The existing production
implementation already supplies the assigned built-in behavior, so this follow-up
changes only fixtures, tests, and evidence documentation.

Declared suites for coordinator execution:

- Rust `app_shell`: existing disabled/custom/configured content, `None`, skip
  target uniqueness, caller heading and landmark assertions.
- Rust `app_shell_closure`: `all_breakpoints_preserve_ssr_hint_except_none`
  checks both hint values against all six choices, emitted cutoff metadata,
  generated toggle/drawer versus inline rail, default `Md`, one main and no
  injected h1. `configured_drawer_root_is_not_wrapped_in_a_second_dialog`
  verifies the replacement root and absence of the default destinations/dialog.
- Browser `app_shell`: existing native link forward/reverse Tab, skip activation,
  automatic drawer, controlled custom trigger without an automatic toggle, and
  focus restoration.
- Browser `app_shell_closure`: actual viewport transitions below/at/above each
  built-in cutoff (in both directions); `None` despite its true SSR hint;
  disabled/custom modes at phone and desktop widths; controlled requests rejected
  then accepted by the caller; replacement content; forward/reverse native modal
  boundaries and inert underlying controls; Escape return to toggle; first
  focusable skip activation; single main/banner and caller h1; distinct named
  navigation nodes in the accessibility tree; native button Tab delegation,
  earlier input/nested-scroller exclusion, and overflow-driven tabindex removal
  and restoration. Native dialogs may permit browser chrome, but never an
  underlying page control, during boundary traversal.

The supplemental cases are in `ClosureMobileExamples`, outside the seven pinned
catalog arrangements. This is behavioral coverage, not a screenshot comparison
or a claim of pinned appearance, manual device testing, or spoken output.
Only standalone rustfmt, Node syntax checks and `git diff --check` were run.
Cargo and browser execution are deliberately unrun, delegated to the coordinator.

The previously recorded upstream fidelity prerequisites remain: Theme-resolved
breakpoint metadata must be exposed by `src/theme/component.rs` and consumed by
the shell before theme override parity can be tested; full arbitrary mobile slot
composition needs the upstream-owned render modes in `src/side_nav/component.rs`
and `src/top_nav/component.rs`. Those owners are outside this assignment's
allowlist. The new tests cover built-in cutoffs and standard nav composition,
not those blocked capabilities. Parent closure remains with the coordinator.

## AppShell-closure-09: safe-area and catalog contracts

Reviewed the saved AppShell implementation, examples and notes at
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`, recovery notes, and current follow-up
work before extending tests. Read the original `AppShell.tsx`, safe-area unit
and Chromium contract tests, and `AppShellContentOnly`, `AppShellMobileHookUsage`
and `AppShellShowcase` templates and metadata directly at pinned upstream
`476a3153417dbf75c565f7df05b0784e94ddd59e`. No production behavior changes were
needed for this assignment.

Declared executable suites (coordinator runs them):

- Rust `app_shell` and `app_shell_closure`. New
  `content_only_preserves_full_bleed_and_catalog_padding_without_navigation`
  checks spacing zero/six under both SSR hints, one main, the caller heading,
  and absence of navigation, header, drawer, toggle, rail and elevated corner.
- Browser `app_shell`. The existing custom-trigger interaction now additionally
  asserts its surrounding drawer id, expanded state, changing labels and context
  status text, no nested shell, and focus restoration after close.
- Browser `app_shell_closure`. The actual Content Only and App Shell catalog
  examples are checked at 402/874px for navigation ownership, 24px main padding,
  caller heading, desktop destination order and Home selection. New safe-area
  geometry cases use the same Chromium
  `Emulation.setSafeAreaInsetsOverride` command as the pinned upstream contract:
  portrait (62px top/34px bottom), landscape (62px sides/21px bottom), asymmetric
  sides in LTR/RTL, and zero-inset control. Assertions compare header padding and
  item bounds with injected insets, main end padding with 16px plus bottom inset,
  published bleed padding with 16px only, and inline rail sides with zero.
  Test-local document viewport metadata is restored afterwards. A Chromium
  version exposing this protocol command is required; no fallback silently
  substitutes CSS variables for real environment insets.

These are behavioral/geometry contracts, **not pinned appearance proof**.
No reference images were available, and none were fabricated from the port.
For AppShell:10–12 appearance closure, the coordinator must supply reproducible
captures of the original pin (including the surrounding context shell for the
hook example), fixed viewport/DPR/theme/fonts and assets, then run an actual
image comparison of the port against them. Existing differences include local
links, caller h1 rather than template h3, text-only rail destinations and the
adapted product mark. No claim is made that those reproduce original artwork.
For AppShell:09 the shared showcase still needs consumer-owned
`viewport-fit=cover` in `examples/showcase.rs` (outside this allowlist).
Landscape main and inline SideNav side protection remains explicitly
consumer-owned. No physical-device checks or spoken output were performed.

Ran standalone rustfmt on the changed Rust test, Node syntax checks on both
browser suites, evidence JSON parsing and `git diff --check`. Cargo, browser
execution, reference captures and stylesheet generation were deliberately not
run. Parent closure and shared-suite execution remain with the coordinator.

### Integration assertion repair

The coordinator's focused run reported eight passing `app_shell` tests and two
failing `app_shell_closure` tests. The failures were test assumptions, not missing
production behavior: Dioxus SSR emits the numeric cutoff as `data-mobile-width=640`
(without quotes), and a side-nav-only mobile header reuses SideNav as its identity
even when drawer content is replaced. The matrix now checks the actual numeric
attribute serialization. The replacement fixture supplies a separate TopNav so
it can assert that the header survives while the default SideNav destinations,
inline rail, and generated dialog are absent and the replacement root remains.
Production code is unchanged. Standalone rustfmt, Node syntax checks, evidence
JSON parsing, and `git diff --check` were run for the repair; Cargo and browser
execution remain delegated to the coordinator.

### Native modal boundary assertion repair

At integration checkpoint `ab77f164fd8bd287f020e588a01c246d48bff722`,
the coordinator reported all eight `app_shell` and both `app_shell_closure`
Rust tests passing, and the existing `app_shell` browser suite passing. The
closure browser suite reached the forward-Tab modal boundary and failed its
`dialog.contains(activeElement) || !document.hasFocus()` assumption. Native
Chromium traversal can expose `body` as its browser-chrome focus sentinel without
making `hasFocus()` false under CDP. The assertion now permits only that sentinel
outside the modal (never an underlying page control), then dispatches the next
Tab in the same direction and requires focus inside the modal. Both forward and
reverse boundaries use this comparison; inert-control rejection and Escape
restoration assertions remain. No production change or automatic retry was
added. The repaired browser suite is unrun locally, as requested; the coordinator
must execute it. Node syntax, evidence JSON parsing and `git diff --check` were
run locally. The previously documented fidelity blockers remain unchanged.

## AppShell-closure-13: four navigation catalog contracts

Reviewed `AGENTS.md`, recovery notes, and the saved AppShell source, showcase and
browser tests at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` before comparing the
current implementation. Read all four assigned `.doc.mjs` files and their `.tsx`
templates directly from upstream `476a3153417dbf75c565f7df05b0784e94ddd59e`, under
`packages/cli/assets/templates/blocks/components/AppShell/`:

| Template | TSX Git blob |
| --- | --- |
| `AppShellSideNavOnly` | `261aaab5331f11211e75d95f02ea8a49b17e4fd5` |
| `AppShellTopNavOnly` | `32c258dd192120cba6f33a692d2bdfce743cb6c3` |
| `AppShellTopNavWithSideNav` | `7b95410061d1a59c15e16816cc3455e7e2e621b4` |
| `AppShellWithBanner` | `fb8422958028169cdf75d7eac408d9e1742b3fe9` |

All four arrangements already exist, so no production or showcase changes were
needed. Extended executable browser suite `app_shell_closure` targets these actual
catalog nodes at 874px and 402px. Assertions check visible identity ownership,
absence of SideNav in Top Nav Only (including its dialog), exact desktop/drawer
destination order, desktop selected links, SideNav-only's absent desktop header,
one main/caller heading and 24px content padding. Native Enter opens each phone
drawer and Escape restores the trigger. With Banner additionally checks info
status, section container, exact maintenance title/description, header placement,
keyboard Enter dismissal, reduced header height, and survival of both navs and
page heading. Existing Rust suite `app_shell` remains declared; this assignment
adds no redundant SSR fixtures.

**BLOCKED for pinned appearance (AppShell:13–16):** no reproducible reference
captures of these four originals were supplied. The exact prerequisite is a
runnable original-pin capture fixture or original captures with viewport, DPR,
theme, fonts, assets and crop metadata, followed by a test that compares port
captures against those references. The current local product mark, missing rail
icons, caller h1, local links and bounded preview frame remain known adaptations.
No image comparison was added or claimed without those references; DOM/geometry
assertions are only behavioral evidence. Parent closure remains with the
coordinator. No manual device checks or spoken-output claims are made.

Ran Node syntax validation, evidence JSON parsing and `git diff --check`. Cargo,
browser execution and reference captures were not run, per assignment; the
coordinator must execute the declared suites on the combined commit.
