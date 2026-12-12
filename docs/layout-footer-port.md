# LayoutFooter port

`LayoutFooter` is a non-shrinking `div` band with a centered, width-capped inner box. Height (pixels or CSS), native attributes and events, and caller class/style target the band. There is no implicit landmark. A native `aria-label` overrides `label` without emitting two names. Dioxus `onmounted` is the root-ref adapter; class and style are the existing Rust styling surface, not a new StyleX API.

The logical block-start divider resolves from the explicit prop, then the nearest same-layer Layout default, then false. `data-divider` is owned by the component. The inner box applies and publishes all four insets: Layout-edge inset inline and at block end, inner inset at block start. All 11 explicit steps override every edge, including zero. Only eligible direct edge children receive block bleed. Slot placement and dividerless middle-row spacing collapse stay with Layout.

## Pinned originals

Compared against Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. These exact blobs were read and hash-checked against the pinned tree:

| File | Git blob |
| --- | --- |
| `LayoutFooter.tsx` | `34c91e73fbea3ee5de8521d77346ec4d5f73f066` |
| `LayoutFooter.spec.md` | `64c72c6ffc2358eb2c1a8b14897b443ad4dd7033` |
| `LayoutFooter.doc.mjs` | `0e51067dc6743983232205aa9699606e25a6ed61` |
| `LayoutFooterActions.tsx` | `8d3bb631bf8027e43ab56fa0db6ea09b0f2a37b3` |
| `LayoutFooterActions.doc.mjs` | `47a9e53522ef323ddb82fb9030586dbc5957533e` |
| `LayoutFooterShowcase.tsx` | `53661461c19a603d18f0267444cc026f74a4bcb4` |
| `LayoutFooterShowcase.doc.mjs` | `6d5958dd5bebf1048d876ef16cfea8064f86ed86` |

Both arrangements use a responsive 400px Center, a full-width/fill-height Layout, an unmodified muted Card in LayoutContent, and an explicit divider above the end-aligned Cancel/Save pair. Showcase adds the divided header and the divided logical start panel at 140px. The surrounding 16:9 frame adapts the catalog preview metadata; artificial overflow belongs only to the separate contract probe. Both patterns use the existing private demo Toast viewport and the exact pinned Save/discard text, not inline status or actual save/discard operations. Toast row IDs are scoped to their viewport so Stack and these patterns can render at the same time without binding controllers to each other's rows. This is not the public Toast host migration.

## Assigned items: verification only

The pinned source and saved port already agree on the assigned behavior; no public component or named template changes were needed.

| Item | Existing behavior and regression coverage |
| --- | --- |
| `LayoutFooter:02` | All 11 typed padding steps replace the inherited insets. SSR checks their token mapping; the browser probe now uses the actual `padding` prop for every step and measures all four edges and a pagination child that reaches the inner box edges at zero. |
| `LayoutFooter:03` | Numeric or CSS height on the outer band, caller-owned children, optional role and label, and root `onmounted` as the Dioxus ref adapter. There is no footer color/size enum. Existing SSR, virtual DOM, and browser checks cover native attributes, root events and mount bounds, and named versus default accessibility semantics. |
| `LayoutFooter:04` | **LayoutFooter — Actions** already uses the native footer slot with Cancel/Save at inline end beneath scrollable content. |
| `LayoutFooter:05` | **LayoutFooter** already uses the bottom-pinned footer slot alongside the divided header and logical start panel. |

For both named templates, the updated browser probe temporarily forces content overflow and checks that scrolling leaves the footer pinned and Save at inline end in LTR and RTL. The actual examples retain the original muted Cards and Toast actions.

## Verification and integrator handoff

Earlier integration recorded the WASM showcase and six affected Chrome suites passing. That evidence predates the added tests. No browser or Rust build was run for this update. Run `cargo test --locked --test layout_footer --test layout` and the updated probe against the integrated showcase under the shared browser lock:

```sh
SHOWCASE_URL=http://127.0.0.1:8125 node tests/layout_footer.browser.mjs
```

- Verify the two named arrangements at the pinned preview ratio: muted Cards, logical 140px sidebar only in Showcase, divided bands, and Cancel/Save at inline end. Compare to the pinned originals in the same theme and viewport, including narrow width and RTL; the assertions do not establish visual/raster parity.
- Exercise both buttons with keyboard in both arrangements. Verify the exact Toast body, no inline feedback, focus preserved on activation, F6 to Dismiss and focus return on dismissal. Verify announcement with assistive technology and compare Toast presentation/timing with the originals. The probe also checks simultaneous Stack/Footer rows for distinct IDs and independent dismissal; page-wide arbitration between open demo viewports is not a public host contract.
- In the separate contract probe, scroll only LayoutContent; the footer must stay pinned. Check root mount/click delivery, the named landmark and the role-free default in Chrome AX, the real Card/Layout inset split and width centering, and dividerless adjacent spacing collapse without leaking into the nested Layout. The logical edge checks also cover publication, bleed, explicit and zero insets, and vertical-writing border placement. AX is not a screen-reader speech check. Compare other engines and manually check keyboard scrolling and announcements as applicable.
- The shared `tests/layout.browser.mjs` width fixture now uses divided side panels so the dividerless 16px overlap per panel does not offset the measured scrollport edges. It checks that the footer and header interiors share a width cap while their dividers remain full-width, in LTR and RTL. No production layout or named example changed in this fixture repair.
- The overlay inset probe now uses the current Drawer and BottomSheet content boxes for local bleed, rather than their unpadded dialog shells. The shared Layout CSS reset also applies to BottomSheet's standalone root, following pinned `Layout/overlayPaddingReset.stylex.ts` (blob `7c4acbe00d29e9f6e7bc31e6f9fc4878b517e179`). The probe expects both bands in all three modals to fall back to 16px padding with no inherited width cap, while the background bands keep 24px padding and their 280px cap. `LayerContentBoundary` separately isolates the inherited divider default. The full-bleed Divider must reach the edges of the local content box at explicit 12px (Dialog), zero (Drawer), and default 16px (BottomSheet) inline padding. This repair has not been rerun in Chrome.

## LayoutFooter-closure-02 handoff

The footer implementation and named recipes were unchanged from the tree at `f8e2af308`. The browser contract probe now measures a caller-owned status output in a 3.5rem band alongside its existing numeric-height mount, landmark, pagination, and padding cases. The Actions assertions check the named recipe and verify that scrolling actually moves the muted Card while leaving the footer in place directly below the scrollport.

`tests/layout_footer_closure.browser.mjs` captures the real Actions recipe and an isolated source replay of `LayoutFooterActions.tsx` at the pin above, using the catalog's 16:9 frame. It decodes each pair of PNGs and requires exact RGBA agreement in Neutral light/dark, LTR/RTL, at 400×225 and 320×180. This covers resting paint; the separate behavior suite checks Toast activation and focus, not Toast paint or timing. Both browser suites and the `layout_footer` Rust suite await the coordinator run. No new visual pass is claimed here.

## LayoutFooter-closure-05 handoff

The saved queue result at `f8e2af308` points to `100bc6d3`, a width-probe fix for the shared Layout example. The named `LayoutFooterShowcase` already matches the pinned slot structure; no production code or showcase changes were needed.

`tests/layout_footer.browser.mjs` checks the named Showcase title, the divided header and 140px logical start panel, the three muted Cards, and secondary Cancel followed by primary Save. Its forced-overflow probe verifies in LTR and RTL that the Card moves 48px while the footer stays directly below the scrollport at the Layout bottom and Save stays at inline end. The keyboard checks exercise both actions, their exact Toast text, F6 dismissal, and focus return.

`tests/layout_footer_closure.browser.mjs` now also captures the full mounted Showcase recipe and a separate Shadow DOM replay lowered from the pinned `LayoutFooterShowcase.tsx` and its catalog descriptor. Both are captured offline with bundled Figtree in Neutral light/dark, LTR/RTL, at 400×225 and 320×180. The test decodes each screenshot pair and requires zero changed RGBA pixels, including the header, sidebar, Cards, and footer. This compares resting paint against a reproducible pinned-source replay, not screenshots from a published catalog build. The Actions comparison is retained.

## Open verification

The coordinator runs the declared Rust and browser suites. Toast paint and timing, other engines, manual keyboard scrolling, and screen-reader speech are not verified by this assignment. The checklist remains open.
