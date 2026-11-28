# Outline checkpoint

`src/outline/` renders a named table-of-contents landmark with native fragment links and a caller-controlled current location. It preserves document order, percent-encodes heading IDs, inherits the shared link renderer, and uses logical indentation at both densities.

## Pinned comparison

Compared with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e` and matched the cached Git blob hashes against the recursive tree:

| Source | Blob |
| --- | --- |
| `Outline.tsx` | `70646fea84e431aacb1d25e1f58b7393048472c1` |
| `Outline.spec.md` | `4a6b29a13ae78eeb7c91cc47bddb1ec6aab9ddbb` |
| `useScrollSpy.ts` | `4f5bb389d576c14a133c6c58b8786b31c0cd2fce` |
| `OutlineShowcase.tsx` | `e3f3a5ca2fdfc15247358cf7d88a2e973c8e4fc5` |
| `OutlineDeepNesting.tsx` | `c034897582daff706c42405fe18760d68d2d4bd1` |
| `OutlineDensity.tsx` | `6a43c6aca11cbe3c52c58a1957b33ce7c3f9a60f` |
| `OutlineControlled.tsx` | `2185cb89ac03b5852fc3da6d39e15264d8a26a0c` |

The standalone indicator follows the caller's current row. Instead of CSS anchor positioning, the Rust port uses the visible row index and the same token-derived line height, block padding, and gap as the single-line rows. The marker stays hidden when no row matches. Browsers without `lh` keep the static current-row marker; reduced motion snaps rather than sliding. The showcase now includes the default, deep nesting, and side-by-side density templates, with real fragment destinations. Previous/Next in the controlled example update the caller-owned highlight; native link clicks navigate but do not update that state.

## Remaining requirements

- Uncontrolled scroll-spy (including nearest scroll ancestor, explicit scroll container, and fixed-header offset composed with heading scroll margin) and active-ID change notifications from spy or link selection.
- Smooth scrolling with a caller-scroll opt-out that still updates active state and hash, paired navigation callbacks covering interruption, and reduced-motion instant navigation.
- Space activation and the focus behavior for managed scrolling. Native Enter and fragment navigation are unchanged.
- DOM- and Markdown-generated examples, including the shared Markdown heading-ID namespace and streaming behavior.
- Browser comparison of indicator geometry, movement, and forced colors, including published visual parity. The spec's reduced-motion coarse-pointer cross-fade is not implemented.

The focused `cargo test --locked --offline --test outline --example showcase` run compiled the native showcase and passed all three Outline SSR tests. Formatting and the generated CSS bundle check passed. No browser checks, WASM build, Clippy, or full suite were run. The original checkpoint's Chrome coverage verified naming, indentation, and Enter navigation; it does not cover this update.
