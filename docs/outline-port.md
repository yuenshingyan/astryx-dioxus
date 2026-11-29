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

| `useOutlineFromDOM.ts` | `ee133e2a801c56ede4755cae34af48aa73a93746` |
| `useOutlineFromDOMHookUsage.tsx` | `f0dcfa87b0025e0ec2f9684d7d40b6d5ed131f00` |
| `useOutlineFromMarkdown.ts` | `7d96fc2c10ae7ac294fece0b536f7edb1f48a233` |
| `useOutlineFromMarkdownHookUsage.tsx` | `f8aa1202d6aa1db0e744856c50b2ae13b550e32e` |
| `Markdown/plugins/headingLinks.ts` | `40e02017bdedb37dbe8332e167e5f9e40ae5cf67` |

## Implementation

- **01–02, 05, 09, 17:** Retains the SSR marker, token-derived indicator geometry, compact/default rows, and flat native anchors. Levels 1–6 use the pinned four indents (1–2 and 5–6 share an indent). Both density examples now update from the same selection to demonstrate the marker moving. Links remain in the normal Tab order; Space uses the same activation path as native Enter.
- **03, 08, 10, 14:** Controlled state disables the spy and receives link selections without mutating caller state. The Controlled showcase uses that callback and retains Previous/Next and status. Basic shows an uncontrolled sticky outline with a scrollable article and reports spy changes. Tracking uses live positions, choosing the last heading past the activation line, with first/last fallbacks at the bounds.
- **04, 06–07, 12–13:** The mounted web panel ref overrides nearest-ancestor detection. Both activation and landing use the scrollport top plus the offset and the heading's own `scroll-margin-top`. Managed navigation moves only the resolved root, including at zero offset (unlike upstream's zero-offset `scrollIntoView`, which can move outer roots). It updates the fragment and focuses the heading without an extra scroll. `has_scroll_on_click: false` leaves scrolling to the caller and resolves immediately. Reduced motion uses an instant jump. `on_navigate_end` means resolution, including wheel/touch/key interruption, supersession, or timeout; it does not imply arrival or fire on unmount. The sibling panel example clears and replays a heading flash with these callbacks.
- **18:** The Article example observes the article's h1–h6 elements; Add section appends a heading and the observer derives its link from the DOM. The Outline-owned hook is included directly by the showcase until `src/lib.rs` can re-export it.

Reused the preserved mounted-ref navigation and DOM observer contributions (`704e381`, `9c89b50`) as the starting point. The checklist remains open.

## Verification only

- Focused SSR assertions cover the six-level flat list and named examples. Existing SSR assertions cover density, marker markup, and pinned arrangement. Run `tests/outline.rs` with the coordinator's Rust checks.
- `tests/outline.browser.mjs` covers Tab/Enter/Space and heading focus, indicator height/alignment and movement at both densities, controlled link updates without scrolling, automatic/explicit pane tracking, wheel interruption and instant resolution, and the appended DOM heading link. This browser coverage is authored, not run. Published visual parity, forced colors, assistive technology, and browser listener cleanup are not verified. The upstream spec's coarse-pointer cross-fade is not part of this jump-instantly implementation.

## Blocked

- **11, 19:** `src/markdown/component.rs` and `src/markdown/mod.rs` lack the shared heading-links extension and streaming finality API. The renderer and `use_outline_from_markdown` need the same namespaced, depth-first heading IDs and finality, including IDs consumed by nested headings that Outline does not list. Do not substitute a separate slugger or hand-maintained destinations.
- **18 public API:** `src/lib.rs` is outside the assignment. Register `use_outline_from_dom` in `src/outline/mod.rs`, re-export it through `src/lib.rs`, and switch the showcase to that export when authorized.

Formatting, JavaScript syntax, and `git diff --check` passed. A Node mock exercised the composed landing line, wheel interruption, reduced-motion Space activation, caller-owned scrolling, and DOM observer updates and cleanup. It is not browser evidence. No Rust build, SSR run, browser, or generated CSS update was started; these are coordinator checks.
