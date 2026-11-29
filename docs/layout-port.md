# Layout checkpoint

`src/layout/component.rs` composes five logical slots with the public Layout regions, or with arbitrary caller elements. The outer root owns mount callbacks, native attributes, caller styles, and `data-height`. The inner stack resets inherited Layout-specific sizing and outer insets. Slot presence and divider defaults update without remounting content; a layer boundary clears inherited defaults. Conditional empty nodes and fragments count as absent. A caller component that itself renders nothing is still a supplied slot, as its output is not inspected.

`content_width` keeps a single LayoutContent scrollport at the edge with zero or one side panel when the width can participate in alignment arithmetic. Both panels, arbitrary content, intrinsic widths, percentages, and bare variables use the constrained composition where applicable. A LayoutContent inside a side panel cannot qualify the middle row for open-edge alignment. CSS `"0"` is lowered to `0px` like numeric zero so it can be subtracted from a length. LayoutPanel receives its logical side from Layout rather than from example CSS.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Layout.tsx` (Git blob `73bea724b5de6749e38adf488c8d85bb2b738095`), `Layout.spec.md` (`c4fa592a3c4b22c9e148363eb661eaa1dfbf06bb`), and seven JSX templates with their catalog descriptors. The showcase adapts Lists with native static lists. Panel resize, sliding collapse, and focus handoff still depend on `useResizable` and LayoutPanel integration; the existing ResizeHandle is a standalone keyboard-only separator. The complete upstream overlay CSS reset contract has not been ported or verified across overlay components. The migration checklist stays open.

At the previous checkpoint all five standard Rust checks passed. Chrome verified seven showcase arrangements, logical RTL panel order, conditional removal, edge scrolling and inset alignment. The four Layout region suites, StackItem, and showcase navigation also passed.

This follow-up's five focused SSR tests verify slot composition and native semantics, root metadata, divider context isolation, and width-path selection; they do not measure layout. The native showcase target also compiled. The new browser probes cover the constrained arbitrary-content lane, string and numeric zero, asymmetric inset escape, fill versus auto, adjacent-header flush, and nested padding/width reset. The caller-owned landmark has a separate Chrome AX assertion. These probes await the integrator's browser run; there is no new Chrome DOM/AX or computed geometry/paint evidence, no published raster comparison, and no manual screen-reader speech verification.

AppShell already applies Layout's CSS reset at its root. Overlay-wide inset isolation still needs the layer surface owners to apply and verify the full reset at their DOM roots; `LayerContentBoundary` resets Rust contexts without creating a DOM node. The named AppShell composition and template appearance are not signed off by SSR or arrangement-presence checks.

## Remaining verification

The source comparison against `476a3153417dbf75c565f7df05b0784e94ddd59e` covered `Layout.tsx`, `Layout.doc.mjs`, `docs/specs/components/Layout/Layout.spec.md`, and the seven template implementations and descriptors. The existing Rust component already implements children fallback, explicit content precedence, conditional slot suppression, fill/auto, local outer-inset tokens, and the constrained/open-edge width split; this pass did not change those paths.

The showcase now includes the documented Orders page inside a height-bounded, full-bleed AppShell. AppShell owns the main landmark; the example gives the end panel a complementary role and the name “Order details.” The page Layout deliberately passes no padding. The seven catalog titles, body copy, file-browser stacks and muted Card, and Projects band alignment follow the pin. Static ListItem selection is expressed with caller-owned `aria-current` and the selected paint token until its own selection API is available. Full Bleed retains the pinned muted Section and adds a Table to demonstrate the documented edge-to-edge use case.

- Recheck live slot disappearance and edge movement; fill in a height-constrained parent and growth in auto; all spacing tokens and nested container/default inset isolation.
- Measure full-bleed dividers and the zero-, one- (start and end), and two-panel width paths in both directions, including percentage and percentage math, intrinsic and bare-variable fallback, and arithmetic for a length-valued `calc(var(...))`.
- Check the Orders page's heading, main and complementary landmarks, end placement and spacing-4 inset inside the full-bleed shell. Compare all seven rendered templates against the pin; account separately for the added table in Full Bleed.
- Cargo and browser checks were not run for this pass. No new rendered, AX or manual assistive-technology evidence is claimed.

```sh
SHOWCASE_URL=http://127.0.0.1:8128 node tests/layout.browser.mjs
```
