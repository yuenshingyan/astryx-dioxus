# Overlay implementation checkpoint

Reviewed `Overlay.tsx`, `OverlayScrim.tsx`, `overlay.markers.stylex.ts`, `useOverlay.tsx`, the English API docs, and all four templates at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. The checklist stays open.

## Implementation

- **01–02:** Retained the existing CSS reveal modes and controlled precedence. Reused the saved Overlay-owned touch binding from `ef9c7af`: on devices without hover, eligible surface taps toggle either hover alias, whether the scrim fills the surface or is a strip. Explicit `is_open` takes precedence. The shared clickable-container guard excludes nested controls and text selection. On devices without hover, keyboard-visible focus can reveal the hover modes without pointer focus keeping a tapped overlay open.
- **04:** Base media still comes before required overlay content inside the bounded root. The existing host attribute API now composes caller click and mounted handlers with the internal touch binding, without changing the props shape. `onmounted` is the Dioxus bridge to the native root ref. Set clipping radius on the container; upstream's automatic child-radius copy is not included in this checkpoint.
- **05–07:** The existing offline image examples now use the pinned names and text styles: **Overlay — Bottom Strip**, **Overlay — Hover Reveal**, and **Overlay**. The controlled example also exposes the hover alias and light top strip; a focus-only example demonstrates the transparent case.

## Verification-only and manual checks

- **03:** No missing scrim, placement, or alignment variants were found. Existing `OverlayScrimMode::None` is the equivalent of `scrim={false}` and preserves the ambient theme.
- `tests/overlay.rs` covers the reveal mappings, both controlled overrides, scrim themes and placement attributes, and host attributes/base-content order. `tests/overlay.browser.mjs` exercises offline images, example headings, fill/top/bottom geometry, reduced motion, hover and focus reveal, touch toggling and overrides, nested-control handling, and caller attributes, click handler, and mounted ref. They have not been run for this checkpoint.
- Visual comparison against the upstream examples, responsive clipping, alignment in RTL, and manual keyboard/assistive-technology checks (including keyboard use on a device without hover) remain open.

## Blocked

- **08 — useOverlay — Product Quick View:** The saved Card-owned example in `ef9c7af` / `abfac3c` still needs the crate-root hook export in `src/lib.rs` and the pinned image `tests/fixtures/overlay/light-product-1.png`. Both are outside this assignment. No substitute example was added. Verify pointer hit testing of the link above the revealed bottom strip and Tab order from the image link to Quick view once the example can be wired in.
