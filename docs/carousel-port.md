# Carousel: native scrolling checkpoint

`src/carousel/` renders a named region with keyed, named slides, optional CSS snapping, and optional logical previous/next buttons. The scroller enters the tab order only on overflow. When a focused edge button disappears, focus moves to the scroller. Button scrolling respects reduced motion.

Pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Carousel/Carousel.tsx` (`571b92e0125c6986f2be3f2d3e94e5829518ecfe`), its spec (`5674ed79f4ee201e1aae20dbf767d579a41ef692`), and the Workflow steps showcase (`77085094b1df4356ffe6fda46ce5aa6719b12ab5`). The adapted showcase retains the five workflow cards and buttonless snap arrangement, and adds an RTL navigation example.

After bringing the earlier local checkpoint forward to the split CSS layout, the CSS bundle check, all five Rust checks, and the Carousel, ScrollableArea, and showcase-navigation Chrome suites passed. The focused suite verified accessible region and slide names, keyboard scrolling, RTL edge controls, focus handoff, and removal of the scroller tab stop when the content fits. The edge-fade follow-up uses the same overflow detection for navigation buttons and masks. It fades only edges that have more content, mirrors in RTL, and can be disabled with `has_edge_fade: false`. Forced colors omit the mask; the scroller’s keyboard focus outline is drawn outside the mask. The bundle check, all five Rust checks, and the same three Chrome suites passed. Chrome checked computed masks at the start, middle, and end, on resize, with the opt-out, and under forced colors. Looping, imperative navigation, iOS snap paging, and visual parity remain open. The checklist remains open.

## Shift+wheel follow-up

The existing Carousel scroller owns a non-passive wheel listener only while its content overflows, using the same greater-than-1px threshold as its tab stop. It removes the listener when content fits again or the controller is torn down. Following the non-paging path in pinned `Carousel.tsx`, it leaves already-handled events, unshifted wheel input, horizontal trackpad input, and zero vertical deltas alone. For Shift+wheel with only a vertical delta, it prevents the native default without stopping propagation and passes the raw `deltaY` to horizontal `scrollBy({behavior: 'auto'})`. It does not reverse the physical delta in RTL or release the event at an edge while the row still overflows. The browser handles clamping and any existing CSS snap; the existing scroll observer still updates fades, buttons, and edge focus behavior.

`node tests/carousel_wheel.mjs` passed against the production controller with simulated DOM and observer boundaries. It covers listener registration/removal as overflow changes and on teardown, input filtering, raw deltas, and consumption at exhausted edges. The showcase points to existing non-snapping LTR and RTL rows for manual comparison. Formatting, CSS bundle verification, the renderer-independent library check and Clippy, and the wasm showcase type check also passed.

No preview, browser test, or full suite ran for this follow-up. Real wheel/trackpad defaults, native snap settling, and edge focus during wheel scrolling remain unverified in browsers. The scroller CSS was left unchanged, so `auto` follows the port's existing scroll behavior rather than importing upstream's smooth CSS default. Looping, touch parity, snap paging, imperative control, and broader visual parity remain open.

## Button navigation step

Previous and Next now request the larger of one first-slide width or one viewport minus half that slide's width, matching the non-paging path in pinned `Carousel.tsx`. With narrow slides, the requested step leaves some overlap between views; with a wide first slide it can exceed one viewport. The browser still handles clamping and any snap settling. RTL, reduced motion, and the existing edge and focus behavior are unchanged. The focused Node controller check verifies the requested steps; browser settling was not checked.

Looping with persistent edge buttons still needs a compatible opt-in API. A defaulted `has_loop` prop would add a field to the exported `CarouselProps`, breaking existing struct literals and exhaustive destructuring. None of the pinned named examples configures loop, and no loop approximation or API change was added.

## Named arrangements

Compared the four template metadata files and implementations, Carousel's docs, spec and implementation, and the separately owned SnapPaging sources against the Git blob IDs in `/tmp/astryx-next/tree.json` for `476a3153417dbf75c565f7df05b0784e94ddd59e`.

| Pinned template | Showcase behavior |
| --- | --- |
| `CarouselCards` | Five feature cards use native start snapping and the existing overflow-driven buttons and fades. |
| `CarouselShowcase` | The existing workflow row retains its five steps and buttonless native snap. |
| `CarouselSnap` | Five named team cards with large Avatars and role Badges use native start snapping and the existing overflow-driven buttons. |
| `CarouselSnapPaging` | Not implemented: the separately owned `useSnapPaging` hook and pager are not ported, and the Rust `has_snap: bool` cannot accept a paging value without a compatible attachment API. Ordinary CSS snap cannot provide the example's one-view/one-card-per-flick switch. |

The existing controller is unchanged. The native showcase type check and focused Node controller test passed. Web build and browser comparison of the new rows remain open: check card layouts, snap settling, edge controls/fades, and keyboard and assistive-technology behavior. The imperative handle and full visual parity also remain open.
