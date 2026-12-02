# LayoutHeader port

`LayoutHeader` renders a non-shrinking outer `div` and a centered inner content box. Height, caller styling, native attributes, and mounted callbacks target the outer band. Numeric and ordinary CSS heights use the existing height declaration, and CSS-wide keywords apply to `height` itself rather than to a custom property. Caller styles still win through the existing cascade. `dioxus::events::onmounted` in `attributes` is the Dioxus root-ref adapter. No landmark is added by default, and a forwarded `aria-label` takes precedence over `label` with only one attribute emitted.

The logical block-end divider uses `--color-border`. An explicit choice overrides the Layout default, which stops at `LayerContentBoundary`. Reflected `data-divider` stays component-owned; the neighboring spacing collapse is already implemented by Layout/LayoutContent, not by the header. The inner wrapper consumes Layout's width and inset variables, publishes its applied padding, and only grants block bleed to eligible direct edge children. A per-edge block-end override wins over uniform padding, including when set to zero. For an intrinsic-height header, zero docks the last in-flow child's edge against the divider's inner edge; it does not distribute extra space in a separately fixed-height header.

## Pinned source and showcase

Git blob checks against the exact tree at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`:

| Source | Git blob |
| --- | --- |
| `Layout/LayoutHeader.tsx` | `c1f8e356e5bf1b5c0eed85cb20c499a18e484a35` |
| `Layout/LayoutHeader.doc.mjs` | `9b3b574f57c989966056d55ac0d13dda316c928c` |
| `LayoutHeader.spec.md` | `5716d7a8609b4f4b9fe1e1efed48f974470f029c` |
| `LayoutHeaderShowcase.tsx` / `.doc.mjs` | `e3fd0738ce1317ab9086e7d2bc687d49b780ff2e` / `32a286f47dd9bbb46fe73e2ac210a839bf4e23b7` |
| `LayoutHeaderWithActions.tsx` / `.doc.mjs` | `8ff79f3fa5b14a95985525f977b2e50058c92f7e` / `8d6e219cc1abe9173e23a5124e781753ee09eccf` |

Both patterns use real `Layout` fill and `LayoutContent` scroll slots in 400px-wide, max-100%, 16:9 preview frames. Showcase includes Export and New Item in an action group, the 140px divided start panel, and the divided footer; With Actions has a single direct New Item action and no side or footer slot. Both retain the source's muted Cards and exact action messages.

## Agent-02 checklist handoff (items remain open)

- **Implemented — :04 and :05:** Exposed the existing arrangements under the named `LayoutHeaderShowcase` and `LayoutHeaderWithActions` examples, with the requested `LayoutHeader` and `LayoutHeader — With Actions` titles. Both now use the public `use_toast` and a shared `ToastViewport` scoped to these previews instead of the private demo controller. The browser regression checks titles, primary actions, slots, pinning during scroll, and action messages with F6/dismissal and focus return through the public host.
- **Verification only — :02:** The existing component already implements all eleven steps for both props and block-end-only precedence. A browser matrix now rotates the override to cover both `padding = 0` with a nonzero override and `padding_block_end = 0` with nonzero uniform padding. It checks applied and published values on all edges and the last child's distance to the inside of the divider.
- **Verification only — :03:** No component API change. Existing tests cover root attributes, absence of an inferred landmark, and the mounted-root adapter. The browser test now also checks the height of a header sized with `calc()` and the accessible app navigation and toolbar composed inside it. There is no header-specific color or size variant.
- **Blocked implementation:** None identified within these items.
- **Not run in this pass:** Rust/wasm checks, CSS bundle verification, and browser execution are coordinator-owned. Matched visuals for both exact-pin templates (including narrow frames, theme/mode, font, and direction), another browser engine, and manual landmark, keyboard, and screen-reader checks remain open.

## LayoutHeader-closure-02 verification

The recovery notes and requested saved tip `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` were reviewed. That tip changes Stack Toast verification only; its tree already contains the Header work from `a2781b21`. The current Header implementation and showcase retain that work. No production changes were needed for :02–:04.

For :04, [`showcase-reference.html`](../tests/fixtures/layout-header-closure/showcase-reference.html) independently replays the settled `LayoutHeaderShowcase` tree from the pin above. It inlines just the relevant Center, Layout/region, Stack, Heading, Button, and Card declarations from the pinned `packages/core/src` implementations and `theme/tokens.stylex.ts`. The colors, type settings, radii, and Card inset come from `packages/themes/neutral/src/{neutralTheme.ts,neutralPaletteRefs.generated.ts}`. The replay does not import the port stylesheet or copy its markup. Both captures use the same bundled Figtree and a 16px root. The 16:9 frame comes from the pinned template descriptor; catalog chrome is excluded.

With the coordinator's browser and showcase already running, run:

```sh
CDP_URL=http://127.0.0.1:9222 SHOWCASE_URL=http://127.0.0.1:8124 \
  node tests/layout_header_closure.browser.mjs
```

The suite captures the source replay and the full rendered Rust recipe in matching 400×225 and 320×180 frames at DPR 1, in Neutral light/dark and LTR/RTL. It rejects a flat reference and requires exact decoded RGBA equality, reporting the first changed pixel on failure. This is a pinned-source replay, not a capture of the published catalog or a built upstream React/StyleX bundle. Keyboard actions and scroll pinning remain covered by `layout_header.browser.mjs`; the replay only compares resting appearance. Cargo and browser execution were deferred to the coordinator. No manual device or spoken-output checks are claimed.

## LayoutHeader-closure-05 verification

The saved tree and recovery notes confirm that `LayoutHeaderWithActions` already renders the divided Dashboard header with a single direct primary New Item button, above a muted Card in `LayoutContent`. No production changes were needed. `layout_header.browser.mjs` checks the named recipe, exact action count and variant, direct title/action adjacency, accessible names, and that overflow scrolls the content below the stationary header. It also checks the keyboard-activated toast message, F6 dismissal navigation, and focus return.

`layout_header_closure.browser.mjs` now also captures the With Actions frame. Its independent shadow-DOM replay uses the shared pinned declarations from `showcase-reference.html`, but its own header-and-content slot tree from `LayoutHeaderWithActions.tsx` and the 16:9 aspect ratio from `LayoutHeaderWithActions.doc.mjs` (blobs above). The same command compares the replay and the mounted Dioxus recipe at 400×225 and 320×180 in Neutral light/dark and LTR/RTL, with bundled Figtree at DPR 1. The test rejects a flat reference and requires zero differing decoded RGBA pixels in each pair. This verifies resting appearance against a pinned-source replay, not the published catalog or toast appearance. Browser execution is deferred to the coordinator.

## Earlier integrator verification (before this pass)

The previous Chrome checkpoint verified the earlier mock arrangements and one action, plus computed inset, cap, bleed, and logical-border values. It did not verify current slot composition, AX, or raster parity. Focused Rust coverage exercises default markup, native label and reflected-divider precedence, actual Layout divider defaults and layer isolation, padding inputs, height serialization, and virtual DOM listener targets. All seven focused Rust tests passed and the native showcase test target compiled through `cargo-slot test --locked --test layout_header --example showcase`. Formatting, the CSS bundle check, and the browser script's syntax check passed. These checks do not prove live mounting, paint, or speech.

Run the existing focused scenario on the integrated showcase under the shared browser lock:

```sh
SHOWCASE_URL=http://127.0.0.1:8124 node tests/layout_header.browser.mjs
```

- Chrome verified both slot arrangements, scroll pinning, all three keyboard-activated messages, F6 navigation to Dismiss, and focus return after dismissal. Manual speech verification is separate and remains open.
- Confirm native mounted-root identity, bubbled activation, the explicitly named region, and absence of an inferred landmark in Chrome AX. Compare themed divider paint, no-divider spacing collapse and its nested Layout reset, centered capped width, published versus applied insets in a Section, full bleed, real docking at zero, CSS `inherit`, and the vertical logical border. Compare both exact-pin templates at matched viewport, font, theme/mode and direction, including a narrow frame; the automated geometry checks are not the visual comparison. Check another supported engine and record manual landmark/keyboard/screen-reader results.
- The shared Layout CSS reset prevents Dialog, Drawer and BottomSheet from inheriting background padding and width caps. The integrated LayoutFooter browser probe checks both Header and Footer inside all three real modals. `LayerContentBoundary` remains a separate Rust context mechanism.

The integrated WASM showcase and six affected Chrome suites passed. Matched visual comparison, other engines, manual speech, and the full Rust suite remain open.
