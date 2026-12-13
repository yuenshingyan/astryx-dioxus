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

## Overlay-closure-05 focused audit

Read `AGENTS.md`, this checkpoint, `docs/use-overlay-port.md`, and
`docs/queue-recovery.md`. Reviewed saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier only) and
`ef9c7af:examples/showcase/overlay.rs` before repeating work. Re-read the four
pinned Overlay templates, `Overlay.doc.mjs`, `useOverlay.doc.mjs`, `Overlay.tsx`,
`OverlayScrim.tsx`, `useOverlay.tsx`, and `overlay.markers.stylex.ts` from
`meta/astryx` revision `476a3153417dbf75c565f7df05b0784e94ddd59e` via raw GitHub.

The current production examples already contain requirements **05–07**. No
production code or styles were changed. Added direct showcase coverage:

- `overlay_closure` Rust suite imports the actual showcase module.
  `bottom_strip_showcase_keeps_supporting_text_inside_the_scrim` asserts the
  bottom/start/open attributes, body/supporting inherited-color text, and
  media-before-scrim-before-text ordering.
  `hover_reveal_showcase_has_a_keyboard_entry_before_its_action` asserts the
  root tab stop precedes the hover/fill/center scrim and Quick view action.
  `always_visible_showcase_centers_the_action_and_supporting_heading` asserts
  open/fill/center plus the supporting bold heading and Open gallery content.
- `overlay_closure` browser suite asserts the supporting text's actual bounds
  lie within the visible bottom strip; checks actual content-group and action
  horizontal centers and content-group vertical center in the always-visible
  example; and uses native mouse movement and Tab events to verify hidden →
  hover-visible → hidden → root-focused-visible → Quick-view-focused → hidden.
  It also asserts that the always-visible scrim stays visible after focus leaves.
  The temporary keyboard entry button is test-owned and removed afterward.
- Existing executable `overlay` Rust/browser suites remain declared alongside
  the focused suites. Coordinator execution: `cargo test --locked --test overlay
  --test overlay_closure`, then `node tests/overlay.browser.mjs` and
  `node tests/overlay_closure.browser.mjs` with the built showcase and existing
  `SHOWCASE_URL`/`CDP_URL` harness configuration.

Local checks passed: `rustfmt --edition 2024 tests/overlay_closure.rs`,
`node --check tests/overlay_closure.browser.mjs`, and `git diff --check`.
Cargo, Chrome and runtime browser assertions were not run, per assignment.
No background service, manual device checks or spoken-output checks were used.

**BLOCKED for appearance (05–08):** no reproducible reference captures of the
four pinned upstream templates are available in this worktree. Prerequisite:
coordinator-provided pinned captures with capture state, theme, viewport, font,
asset and engine metadata, plus an executable raster comparison against the
Dioxus render. These new DOM/geometry assertions do not establish visual parity;
no substitute capture or self-comparison is presented as upstream evidence.

**BLOCKED for 08:** the hook is still `pub(super)` in
`src/overlay/use_overlay.rs` and unexported by `src/overlay/mod.rs` / `src/lib.rs`.
`tests/fixtures/overlay/light-product-1.png` is absent. The saved example depends
on both. Prerequisite: approved public hook exposure and crate-root re-export
(`src/lib.rs` is outside this assignment), and restoration of the pinned product
image (also outside the allowed asset path). Then recover the Card-owned example,
mount its bottom strip in the positioned image section, and run native uncovered
image-link hit testing plus image-link → Quick view Tab-order assertions. No
wrapper substitute or test-only hook is added, and no 08 runtime coverage is
claimed. Parent closure remains coordinator-owned.

## Blocked

- **08 — useOverlay — Product Quick View:** The saved Card-owned example in `ef9c7af` / `abfac3c` still needs the crate-root hook export in `src/lib.rs` and the pinned image `tests/fixtures/overlay/light-product-1.png`. Both are outside this assignment. No substitute example was added. Verify pointer hit testing of the link above the revealed bottom strip and Tab order from the image link to Quick view once the example can be wired in.
