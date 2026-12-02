# Section port

Section groups settings, forms, sidebars, and other page regions; Card is for discrete objects. Section's outer `div` owns sizing, caller `class`/`style` (the native CSS counterpart to StyleX), native attributes, and event listeners. Use `onmounted` to access the wrapper instead of a React ref. The inner `div` owns the `astryx-section` theme target, reflected variant, padding, and dividers. Neither box adds a role, name, landmark, or tab stop. Custom variants still reflect their name without a built-in fill.

Explicit padding resolves edge → axis → uniform. Without explicit values, the theme edge/axis precedes the nearest Section's explicit uniform padding, then the theme shorthand, then step 4. Section keeps Layout defaults (from uniform or theme defaults) separate from applied insets (including axis and edge overrides). A nested wrapper escapes the parent's inline insets and only escapes a top/bottom inset at the corresponding child boundary. The separate Layout block-bleed variables are zero unless a direct first/last edge reader qualifies; a deeper reader suppresses publication. Overlay roots stop Section padding inheritance. Ordinary nested Layout and an AppShell layout root are distinct: Layout's inner wrapper clears bleed insets, whereas AppShell applies Layout's full reset at the shell root. The class and regression for the latter already exist in this worktree's base.

Sizing uses pixel numbers or `SizeValue` CSS strings. CSS-wide keywords apply directly to the dimension; using them as private variable values would instead change the variable's cascade. Caller inline style follows generated declarations. The upstream `minHeight`-only limitation is preserved: the wrapper can grow without stretching the inner paint.

## Source comparison

Compared to Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. `Section.tsx` (`65d38e593153e4da761b5e3fe851371311bc9dfd`) and `Section.spec.md` (`23b0528c530c753b156ea92da79d71a2ae35bd7e`) match the pinned Git tree. The same blob check covered `Section.doc.mjs`, all three CLI templates and their metadata, Section tests and stories, shared `BaseProps`, sizing and theme helpers/tokens, Layout's `container`, padding and boundary resets, AppShell's root and its tests, and the templates' Stack, Heading, Text, Icon and Button sources. The local CheckIcon path matches `@heroicons/react` 2.2.0 from the pin, verified against the lockfile integrity hash without installing it.

| Detailed item | Evidence or remaining check |
| --- | --- |
| Built-in variants | Source and markup agree on the three variants. In integrated Chrome, the showcase's computed default and muted backgrounds match the corresponding local theme tokens under both color schemes, and the transparent variant computes to transparent. This is not raster or upstream paint evidence. |
| Divider edges | SSR checks each side independently and checks duplicate suppression. The stylesheet uses the shared border token, physical top/bottom, and logical start/end. Integrated Chrome verifies bottom borders and RTL inline-start. |
| Padding | Prior SSR and Chrome cover spacing, propagation and the overlay reset. The new probe uses actual nested Sections and a LayoutHeader: asymmetric RTL bleed is −20px/−8px inline, with −12px at the first child's top and −4px at the last child's bottom. The LayoutHeader still receives the uniform 24px defaults. A direct first/last reader receives 12px/4px block-bleed publication only without a deeper reader. These new measurements await integration. |
| Sizing and page composition | SSR checks wrapper ownership, pixel/CSS serialization, CSS-wide keywords, caller inline style, and children. With Dividers and the centered settings example show heading-plus-Stack composition. The browser suite now uses actual Section props: `inherit` on all four dimensions must produce a 240×96px wrapper with inherited 260px/80px max-width/min-height and a 96px inner box. With only `minHeight: 120px`, the 25px inner box (24px content plus the bottom divider) must end 95px above the wrapper bottom, preserving FR1. These new assertions await the integrated browser run. |
| Center a Section with a maximum width | The showcase uses the pinned example's 1280px cap and both explicit logical auto margins, using `style` instead of StyleX. Integrated Chrome measures 1280px with 80px on each side in a 1440px host. |
| SectionVariants | SSR checks the pinned title and copy in variant order. Browser assertions cover the vertical Stacks, the extra Transparent wrapper, 24px/4px gaps and 20px insets. See Section-closure-06 for the light/dark reference captures awaiting the coordinator run. |
| SectionWashHighlight | Source-matched pricing content, spacing, Icon and Button. Integrated Chrome verifies the default and muted regions each span the example's width, with 16px and 24px insets respectively. |
| SectionWithDividers | Source-matched three settings groups and two bottom borders. SSR verifies the groups and modifiers; integrated Chrome verifies the reflected default variant, 20px insets, and 1px/1px/0px bottom borders. |

PR #241's full CI and integrated Chrome run passed, including its version of `tests/section.browser.mjs`. No browser, preview or WASM build was run for this follow-up. Formatting, CSS bundle verification and browser-script syntax passed locally. `cargo test --locked --test section` passed all six focused SSR tests through the assigned Cargo slot; it includes the Section showcase module.

The Section padding changes use the hash-checked Layout `container.stylex.ts` (`24d4dcc16a7893c50f3e46214eb9ae3e7c27453a`) and `containerBlockBleed.stylex.ts` (`ea8c69688f12c88ad3c8ae2583112e4e2e89be9c`). The existing port follows FR3 for explicit step 4 propagation; the pinned implementation sets its propagation class only for other explicit steps. This follow-up does not change that existing spec-led behavior.

## Section queue scope (agent-07)

**Implemented:** Added a settings form and muted sidebar to the showcase for Section:04. The caller owns the named form, labeled checkbox, named `aside` and responsive grid; the Sections supply the page surfaces. The sidebar uses a CSS percentage width and numeric maximum width rather than taking over the page's layout. The SSR regression checks the native markup and variant split. The browser regression checks label activation, distinct paint, and the sidebar's 320px cap alongside the form versus its 240px full width below the form.

**Verification only:** Section:01's three variants and Section:04's sizing and child rendering were already present; the component and CSS are unchanged. The existing Section:06 comparison matches the pinned `SectionVariants.tsx` copy, order and nesting; SSR now also guards the example heading and each sample title. The existing browser assertions check the order, padding, gaps and light/dark token mapping. Only Rust formatting, JavaScript syntax and diff checks ran for this queue item; the coordinator still needs to run the focused SSR and browser suites.

**Blocked:** No implementation blockers. Same-theme visual comparison with the pinned template and manual screen-reader verification remain open; a local token check is not a visual comparison. See the remaining evidence below.

## Section-closure-01

The saved baseline at `f8e2af30` already includes the settings/form/sidebar showcase from `51e68d70`. The component and styles are unchanged. The focused SSR suite now compares the omitted and explicit default variants and checks the form and sidebar heading/label wiring. The browser sizing probe uses actual Section props inside four host sizes to distinguish fluid width and height from max-width and min-height clamping.

The initial `tests/section_closure.browser.mjs` raster used a 248×256 light/dark CSS replay of the pinned `SectionVariants` with fixed-size markers replacing the copy. This isolated Section paint, transparency, padding and gaps. Section-closure-06 extends that comparison to the intact copy. The unrelated default story and manual checks below remain parent work.

```sh
SHOWCASE_URL=http://127.0.0.1:8118 node tests/section_closure.browser.mjs
```

The coordinator runs the declared SSR and browser suites; no Cargo command or Chrome run was performed for this assignment.

## Section-closure-06

The saved result already has the pinned `SectionVariants.tsx` copy and arrangement. No component, showcase, or CSS changes were needed. `tests/section.browser.mjs` now asserts that the outer Stack has three children in a vertical flex column, only Transparent has an intermediate vertical Stack, and each sample has a vertical content Stack with a 4px gap. Existing assertions cover variant order and 20px insets; `named_examples_render_sections_and_caller_content` in `tests/section.rs` checks the example heading and exact copy in order.

`tests/section_closure.browser.mjs` now compares the complete variant subtree rather than substituting markers for the copy. It recreates a 320×320, 1× Neutral light and dark PNG reference at runtime from the pinned `SectionVariants.tsx`, `tokens.stylex.ts`, `expandTypeScale.ts`, and Neutral palette. Both captures use the locally bundled Figtree font and the same two-color backdrop. The test samples both fills, the gap and the backdrop through Transparent, then compares every RGBA pixel of the reference and showcase captures. This is a source-derived CSS replay, not a capture of the compiled React template. Use the command above to reproduce; no Cargo command or Chrome run was performed for this assignment.

## Remaining parent evidence

- **Renderer (FR1/FR3–FR5/AR1):** Run the Section suite below. It measures sizing, Layout defaults vs. bleed, and theme/overlay precedence. The native fixture's mount handle must measure the 120px wrapper, not the shorter painted surface. Enter on the child and a click on the wrapper itself must reach the caller listener once each. Tab must visit the children in DOM order without stopping on Section; Chrome AX must expose only the caller-named region, not the inner surface or default wrapper.
- **Shared boundaries (FR3):** Run the existing AppShell suite to verify the already-implemented root reset: zero bleed, a nested 16px default/20px themed inset and a 24px inherited inset outside the shell. No further local AppShell patch is needed. Real-overlay coverage beyond the Section reset fixture depends on the individual overlay owners' full inset resets. End-to-end block-bleed consumption depends on Table's reader; this suite checks Section's publication without asserting Table parity.
- **Appearance (FR2):** The two frozen `core-section--default__neutral-{light,dark}` PNGs in `/tmp/section-476a315` match the pinned Git blobs and manifest SHA-256 values (1024×768, Chromium 149, Linux arm64). Compare `#section-reference-default` against the same story region, with the same scheme, fonts and viewport context; the upstream decorator is inset 12px from the viewport and the paragraph starts at x=52px (12px + 24px + 16px). Do not compare a whole showcase screenshot to the story. The named Variants example is covered separately by the source-derived light/dark replay in Section-closure-06. Local token equality alone is not an appearance comparison.
- **Manual AT (AR1):** With a screen reader, verify that the default Section adds no landmark or focus stop, the caller-named region is exposed exactly once, and child control navigation is unchanged. Neither SSR nor an AX-tree assertion verifies speech. No approval is needed for these verification steps; changing the preserved min-height-only behavior would be a separate parity decision.

```sh
SHOWCASE_URL=http://127.0.0.1:8118 node tests/section.browser.mjs
SHOWCASE_URL=http://127.0.0.1:8118 node tests/app_shell.browser.mjs
```
