# LayoutContent port

`LayoutContent` renders one native `div` that owns the scrollport and holds caller children directly. It scrolls by default and clips overflow when scrolling is disabled. An overflowing scrollport without a caller role gains `role="group"`. Its name comes from the caller label or `scroll_label`; the default `scroll_label` resolves `@astryx.scrollRegion.label` from `InternationalizationProvider`, falling back to English “Content” if the key is not supplied. A different `scroll_label` remains literal. A caller role takes precedence and does not receive an automatic name. The component adds no tab stop. StackItem and LayoutContent share the internal overflow measurement hook. The Rust root-ref adapter is the native `onmounted` attribute (for example, `attributes: vec![onmounted(handler)]`), not a React ref.

Padding defaults to the Layout edge inset where a slot is absent and the corresponding inner inset where a slot is present. An explicit spacing step overrides those base insets; zero also disables alignment gutters. The scrollport keeps its width while inline padding aligns its children to the parent Layout's width constraint. The base inset remains published separately from the alignment gutter. Block bleed is limited to eligible direct edge children. The slot context resets at a layer boundary.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Layout/LayoutContent.tsx`, `Layout/LayoutContent.doc.mjs`, `hooks/useScrollRegionProps.ts`, and the `LayoutContentBasic` and `LayoutContentShowcase` templates. The examples use real Layout slots in bounded frames and named regions rather than nested `main` landmarks. Layout owns the middle row's alignment query box; only the direct content-slot scroller adds its gutter, not descendant regions that inherit the same CSS variables.

## Verification only — coordinator run pending

- **01:** Existing scroll/clip and alignment behavior was retained. The browser test exercises `calc()` content width with real overflow, no/one/two-panel geometry, RTL, a clipped zero-padding region, and a nested Layout reset within `LayerContentBoundary`.
- **02:** Existing spacing overrides were retained. SSR covers all eleven values; the browser test checks inherited padding, a nonzero override, full bleed, and the four published insets.
- **03:** SSR covers direct arbitrary children and caller attributes. Browser coverage checks delivery of the mounted `DIV`, English fallback, live catalog changes, caller role and label precedence, and removal of automatic naming when content fits.
- **05/06:** SSR checks the named examples. The browser test checks scroll ownership against the stationary header, footer, and panel as applicable.

## Blockers and open checks

No implementation blockers in the assigned paths. Browser and Rust test execution is deferred to the coordinator. Matched upstream/Rust visual comparisons, keyboard scrolling, other browser engines, and manual assistive-technology checks remain open. The context fixture does not exercise a real modal's CSS reset.

```sh
SHOWCASE_URL=http://127.0.0.1:8126 node tests/layout_content.browser.mjs
```
