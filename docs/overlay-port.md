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

## Overlay-closure-01 focused audit

Reviewed the current component, scrim, hook, CSS, showcase and tests against
`packages/core/src/Overlay/{Overlay.tsx,OverlayScrim.tsx,useOverlay.tsx,Overlay.doc.mjs}`
at `476a3153417dbf75c565f7df05b0784e94ddd59e` (raw GitHub sources).
Reviewed `docs/queue-recovery.md` and saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb`: that commit changes only the
Stack Toast queue verifier, so there is no Overlay patch there to repeat.
All four assigned contracts already have production implementations; none was changed.

- `overlay` Rust suite: added `controlled_state_overrides_every_reveal_policy`
  (both overrides across all four policies, inert state, no touch-open marker),
  `all_scrim_position_and_alignment_combinations_preserve_content` (27 combinations,
  paint/placement/alignment attributes, content and media-theme presence), and
  `card_base_and_required_action_share_the_host_not_a_popover` (Card-before-scrim
  ordering, host attributes, action content and no popover/dialog semantics).
  Existing tests retain image/video ordering, defaults, aliases and native attributes.
- `overlay` browser suite: extended assertions for relative/clipped host,
  absolute direct-child scrim, all three computed alignment mappings, and actual
  fill/bottom-strip bounds inside the media host. Existing native interactions
  exercise focus/hover aliases, controlled overrides, touch toggling, caller click
  and mounted-root callbacks. These are behavior/layout assertions, not raster
  comparisons or pinned appearance evidence.
- Local checks: `rustfmt --edition 2024 tests/overlay.rs`,
  `node --check tests/overlay.browser.mjs`, and `git diff --check` passed.
  Cargo and browser execution intentionally deferred to the coordinator; no Chrome
  or background service was started. No manual device or spoken-output claim.
  The pinned visual comparison and other parent-closure limits above remain open;
  this focused audit does not claim visual parity or close the parent component.

### Integration assertion repair

The coordinator's `b60f33557bb673437744c3f32e2aa786b1a9afa1` run passed
all seven `overlay` Rust tests but failed the browser alignment assertion:
Chrome serialized `flex-start`/`flex-end` as `flow-start`/`flow-end`.
The browser assertion now canonicalizes only these two equivalent values and
also requires `display: flex`; center/start/end expectations remain distinct.
Re-read the pinned Overlay and OverlayScrim source; no production change is needed.
`node --check tests/overlay.browser.mjs` and `git diff --check` passed locally.
Cargo and Chrome execution remain coordinator-owned and were not run here.

## Blocked

- **08 — useOverlay — Product Quick View:** The saved Card-owned example in `ef9c7af` / `abfac3c` still needs the crate-root hook export in `src/lib.rs` and the pinned image `tests/fixtures/overlay/light-product-1.png`. Both are outside this assignment. No substitute example was added. Verify pointer hit testing of the link above the revealed bottom strip and Tab order from the image link to Quick view once the example can be wired in.
