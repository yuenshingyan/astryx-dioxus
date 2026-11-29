# Outline checkpoint

`src/outline/` renders a named table-of-contents landmark with native fragment links and an automatic or caller-controlled current location. It preserves document order, percent-encodes heading IDs, inherits the shared link renderer, and uses logical indentation at both densities.

## Pinned comparison

Compared with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e` and matched the cached Git blob hashes against the recursive tree:

| Source | Blob |
| --- | --- |
| `Outline.tsx` | `70646fea84e431aacb1d25e1f58b7393048472c1` |
| `Outline.spec.md` | `4a6b29a13ae78eeb7c91cc47bddb1ec6aab9ddbb` |
| `Outline.doc.mjs` | `de8d5b1f38aab9fd5c53342e74ec6fd7d85552b6` |
| `Outline.test.tsx` | `e2281153cdd2128ca70c7593bcbcd52f6fd4b678` |
| `useScrollSpy.ts` | `4f5bb389d576c14a133c6c58b8786b31c0cd2fce` |
| `utils/scrollingAncestor.ts` | `3d90ba283cc92e663f43a19356558d01a187dbf1` |
| `utils/scrollView.ts` | `370a01c654c86ee207d623dd30cb2d165a58dd69` |
| `OutlineShowcase.tsx` | `e3f3a5ca2fdfc15247358cf7d88a2e973c8e4fc5` |
| `OutlineDeepNesting.tsx` | `c034897582daff706c42405fe18760d68d2d4bd1` |
| `OutlineDensity.tsx` | `6a43c6aca11cbe3c52c58a1957b33ce7c3f9a60f` |
| `OutlineControlled.tsx` | `2185cb89ac03b5852fc3da6d39e15264d8a26a0c` |

The standalone indicator follows the current row. Instead of CSS anchor positioning, the Rust port uses the visible row index and the same token-derived line height, block padding, and gap as the single-line rows. The marker stays hidden when no row matches. Browsers without `lh` keep the static current-row marker; reduced motion snaps rather than sliding. The showcase now includes the default, deep nesting, and side-by-side density templates, with real fragment destinations. Previous/Next in the controlled example update the caller-owned highlight; native link clicks navigate but do not update that state.

When `active_id` is omitted, SSR starts on the first nonempty item ID. The browser checks live heading positions against the nearest scrolling ancestor or viewport, including heading `scroll-margin-top`. It keeps the first item before any heading crosses that line and chooses the last item at the end of the scroll range. Scroll and resize updates are coalesced to one per frame. Replacing the item IDs, switching to controlled mode, or unmounting releases the old subscription. The Basic scroll-tracking example uses a scrollable article pane. The public `OutlineProps` shape is unchanged.

## Remaining requirements

- Explicit scroll container, fixed-header offset composed with heading scroll margin, and active-ID change notifications from spy or link selection. The controlled showcase remains button-driven; its link-driven state update is open.
- Smooth scrolling with a caller-scroll opt-out that still updates active state and hash, paired navigation callbacks covering interruption, and reduced-motion instant navigation.
- Space activation and the focus behavior for managed scrolling. Native Enter and fragment navigation are unchanged.
- DOM- and Markdown-generated examples, including the shared Markdown heading-ID namespace and streaming behavior.
- Browser verification of viewport and pane tracking, scroll margins, item changes, switching to controlled mode, and listener cleanup; indicator geometry, movement, forced colors, and published visual parity; and manual assistive-technology checks. The spec's reduced-motion coarse-pointer cross-fade is not implemented.

The existing three Outline SSR tests passed with `cargo test --locked --offline --test outline` through the assigned cargo slot. Formatting, the generated CSS bundle check, and a syntax check of the combined browser script passed. No browser checks, WASM build, no-default-features build, Clippy, or full suite were run for this change. The original checkpoint's Chrome coverage verified naming, indentation, and Enter navigation; it does not cover the indicator or scroll-spy update.
