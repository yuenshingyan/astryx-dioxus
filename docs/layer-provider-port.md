# Layer Provider: viewport sizing checkpoint

## Current local configuration recovery

The additive [LayerProviderWithOptions recovery](layer-provider-toast-options-port.md)
now supplies root toast configuration and the saved provider recipes without
changing `LayerProviderProps`. Explicit toast `Some(0)` now clears its edge;
use `None` for inheritance. That is a deliberate documented-contract choice,
not parity with the pinned runtime's truthiness check. Existing inset/placement
and default-provider assertions remain intact. Full registry/fallback/renderer,
independent appearance, hydration and parent gates remain open.

The subsequent [context owner audit](layer-context-owner-audit.md) maps all 36
pinned Core scoped declarations, including missing owners and shared-context
over-resets. It is source-only; nullable public sizing approval and runtime
context/registry work remain open.

The checkpoint and closure notes below are historical evidence; their earlier
configuration/zero blockers are superseded only by this newer partial receipt.

## Historical viewport sizing checkpoint

`src/layer/layer_provider.rs` supplies logical viewport insets without adding a DOM wrapper. An omitted inset inherits the parent declaration; an explicit declaration replaces it. An explicit empty inset clears the inherited reservation for that subtree. If no edge serializes, the provider supplies no inset style, so the consumer does not opt into inset-specific sizing. Explicit zero values still serialize. `Popover` consumes the nearest declaration for viewport sizing and, in browsers with CSS anchor positioning and named position fallbacks, for keeping the surface out of reserved edges. The provider still owns neither positioning nor stacking.

Pinned Meta Astryx source at `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Layer/LayerProvider.tsx` (`df0ad8c6b64e89dafa5324afafcef693aeb4d4cb`) and its spec (`f3b269d45be4d3d5ea91448e5abf5fc2b6f58500`). The pinned source replaces a nested declaration as a whole; FR2 leaves undeclared edges uncontracted, and FR3 requires a default provider to match no provider. The local showcase compares inherited, overridden, cleared, and unprovided insets.

The earlier sizing checkpoint passed the CSS bundle check, all five Rust checks, and four Chrome suites. The focused browser suite checked nested inheritance and replacement, sibling isolation, reactive clearing, and the Popover width budget. The empty-inset follow-up adds focused SSR tests for emitted styles and reactive subtree clearing/restoration. The Layer inset stylesheet supports reserved-edge placement for Popover. The outer provider exposes the default [Toast host](toast-port.md#host-and-queue); nested providers share it. The current Rust adaptation configures a stack with `ToastViewport`, not a provider `toast` prop; this is a remaining upstream API gap, not equivalent provider behavior. The checklist remains open.

## LayerProvider-closure-01 verification and blockers

Read `AGENTS.md`, these notes, `docs/queue-recovery.md`, and the full saved
result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. That result only repairs
Stack Toast verifier routing; it contains no LayerProvider implementation to
repeat. Retrieved and read the pinned `Layer/LayerProvider.tsx`,
`Layer/toastHost.tsx`, and `docs/specs/components/Layer/LayerProvider.spec.md`
from Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

Production code is unchanged. Added the executable Rust suite
`layer_provider_closure` (not run here):

- `default_provider_has_no_empty_viewport_and_keeps_children_outside_one_nested_host`:
  no viewport before enqueue; exactly one viewport and five newest rows after
  seven enqueues; bottom-end default; application main precedes the viewport;
  no default inset custom properties.
- `explicit_viewport_supports_four_positions_and_nondefault_counts`: all four
  positions and limits 1, 3, 8, and 0 (the existing unlimited convention), with
  exact row counts and newest-message membership. This tests `ToastViewport`,
  **not** a provider toast prop.
- `provider_forwards_all_numeric_and_css_edges_to_layers_and_toasts`: all four
  logical edge declarations, mixing pixel numbers and CSS lengths, appear on
  both the Popover and toast viewport.
- `nonzero_toast_override_wins_only_its_edge_and_leaves_layer_unchanged`: each
  toast-only edge appends its override last, retains omitted provider edges,
  and never changes the anchored layer. This does **not** cover explicit zero.

Existing executable suites declared for coordinator execution: Rust
`layer_provider`, `toast_host`; browser `layer_provider` (executable file
`tests/layer_provider.browser.mjs`). The latter
checks inherited/replaced edges, isolation, actual width budget, reserved-edge
placement in LTR/RTL, and reactive clearing. These are behavioral/geometry
assertions, not reference-image comparisons. The existing Rust
`providers_with_no_usable_edges_leave_the_consumer_unreserved` checks default
and explicit-zero edge serialization; the default provider has zero reservation
without emitting four zero custom properties.

Remaining gaps (not claimed complete):

- **LayerProvider:01 / :03 — BLOCKED by edit scope.** `LayerProvider` has no
  `toast` configuration prop. The separate `ToastViewport` API is only partial
  evidence. Provider configuration needs its public type exported through
  `src/lib.rs` (outside this assignment's allowlist). Also,
  `src/toast/toast_viewport.rs` filters explicit zero toast insets, so `Some(0)`
  incorrectly follows a nonzero provider edge rather than replacing it.
  Prerequisite: authorize edits to those files, then wire provider configuration
  and test zero overrides through that public API.
- **LayerProvider:04 — BLOCKED by edit scope and renderer decision.**
  `src/toast/use_toast.rs` explicitly returns `None` outside a host; there is no
  lazy self-mounted fallback. Prerequisite: authorize changes to that module and
  specify/approve the Dioxus renderer/root lifetime for the fallback. The Rust
  outlet directly references `ToastViewport`; no-empty-DOM-before-enqueue is
  verified, but import-triggered registration/code loading is not established.
  A Rust adaptation of that upstream registration boundary needs approval before
  changing ownership. No registry or substitute fallback was introduced.
- Pinned appearance is **BLOCKED**: no reproducible pinned LayerProvider/Toast
  reference captures with viewport, theme, font and animation-state metadata,
  or executable rendered-output comparison against them, were supplied.
  Prerequisite: coordinator-provided or authorized reference capture generation
  and an actual image comparison. DOM/SSR/geometry tests do not prove parity.

Ran standalone `rustfmt --edition 2024 tests/layer_provider_closure.rs`,
`node --check tests/layer_provider.browser.mjs`, and `git diff --check`.
Cargo and browser suites are intentionally unrun and owned by the coordinator.
No Chrome, service, manual device check, or spoken-output check was used.
Parent closure remains with the coordinator.

### Integration browser fixture repair

Reviewed checkpoint `5e330bfb96a9ecd209e2cd881adf7f57123817bd` and its
reported failure at `bottom reserve flips the panel above`. The fixture used
`100vi` width with a start-aligned anchor at `45vw`: both below and above can
fail the inline-axis fit, allowing the slide fallback instead of a block flip.
The browser test now checks the wide surface's LTR/RTL reserved-edge bounds
separately, then uses a 240px surface for the block-axis flip and clearing
assertions. It waits two animation frames for native placement selection before
reading those bounds; no assertion was removed and no production code changed.
Re-read the saved upstream provider and spec in `/tmp/agent07-LayerProvider*`.

Repair checks: `node --check tests/layer_provider.browser.mjs`, evidence JSON
parse, and `git diff --check`. Cargo, Chrome, and the executable browser suite
were not run, as requested; the coordinator must rerun the declared suites.
The earlier coordinator log reports all nine focused Rust tests passing, but
that is not a local rerun. All remaining prerequisite blockers above still apply.

Repair: corrected the evidence browser suite identifier from
`layer_provider.browser` to `layer_provider`; the verifier appends
`.browser.mjs` itself. Re-read the pinned provider and inspected the current
implementation; no production or test behavior changed. Validated the staged
report with `python3 scripts/verify_queue_contribution.py --list
--require-closure-evidence` (selection only, no Cargo or Chrome).

## LayerProvider-closure-05: nested ownership and examples

Reviewed the recovery notes and full saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(Stack Toast verifier routing only). Read the saved pinned provider and spec;
re-fetched `packages/core/src/Layer/LayerProvider.tsx` at
`476a3153417dbf75c565f7df05b0784e94ddd59e` and byte-compared it with the saved
source. Inspected the local provider, host, Popover, content boundary and inset CSS.
No production code changed: nested providers already share the root toast queue.

- **:05 partial:** added
  `nested_inset_changes_only_subtree_layers_and_keeps_one_root_owned_toast_viewport`
  to `layer_provider_closure`. It enqueues from below two nested providers and
  asserts exactly one viewport, five newest rows, bottom-end default, root 56px
  inset on viewport and sibling/root layers, and only 120px on the nested layer.
  The app main precedes the viewport. Arbitrary outer toast configuration cannot
  be tested through LayerProvider because its `toast` prop is absent.
- **:06 partial / blocked:** existing `layer_provider` browser assertions check
  the actual inline viewport cap, opposite-side flip, reserved bounds in LTR/RTL,
  and restoration after clearing. They do not test safe-area emulation or slide
  when neither side fits. Inspection finds `--_popover-gutter-*` uses
  `max(spacing-2, safe-area)` in `assets/styles/components/modal-and-popover.css`,
  not the assigned spacing-4. Also `src/popover/component.rs` renders `{content}`
  directly, without `LayerContentBoundary`. No content-only membership/body-text
  reset is claimed. Prerequisite: authorize edits to Popover and its source CSS
  (and stylesheet regeneration) outside this assignment's allowlist, then add
  runtime cap/flip/slide, content-boundary and body-typography assertions. Do not
  put resets around application children to compensate.
- **:07 blocked:** topEnd/maxVisible 3 is a provider configuration example,
  not a default. `explicit_viewport_supports_four_positions_and_nondefault_counts`
  covers those values on the separate ToastViewport API only. Prerequisite:
  implement/approve the provider toast API and authorize any required public
  export edits in `src/lib.rs`; only then add the exact provider-around-app
  example. No substitute viewport example is labeled equivalent.
- **:08:** the existing 56px block-end example now renders an actual fixed,
  56px persistent bottom bar while reservation is enabled. The existing toggle
  removes both bar and reservation. Additional `layer_provider` browser
  assertions compare its height/bottom to 56px/innerHeight, check the flipped
  panel bottom against the actual bar top, and assert removal on clearing.
  The example text explicitly states this is not a provider default.

Pinned appearance remains **BLOCKED**: reproducible pinned reference captures
with viewport/theme/font/animation metadata and an executable rendered-image
comparison are missing. Geometry and SSR are not visual-parity evidence.
No manual device or spoken-output checks were performed. Parent closure stays
with the coordinator. Declared executable suites: Rust `layer_provider_closure`,
`layer_provider`; browser `layer_provider`. Cargo and Chrome were not run.
Local checks passed: standalone rustfmt on the changed Rust files,
`node --check tests/layer_provider.browser.mjs`, evidence JSON parsing and
`git diff --check`. Full shared checks remain coordinator-owned.
