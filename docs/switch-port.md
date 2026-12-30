# Switch

## Saved-work recovery

The coordinator combined the saved matrix and With Status rendering/browser
coverage without dropping either enclosing suite. Visible native-label targeting,
explicit held/released button masks, rendered-frame readiness and exact opacity
assertions remain. Eight Rust tests, strict focused Clippy and both browser suites
passed; historical failures are preserved separately.

A trusted native event trace established a production defect: label pointerdown
set the row's press flag, then native mousedown blurred the focused input. A
window blur listener using capture consumed that descendant blur and cleared the
flag, producing the original exact `["0", "0"]` failure. The Switch-owned listener
now handles window-targeted blur without capture. Normal label presses retain
feedback; an additional window-blur cancellation regression retains the guard.
No public API or shared controller was changed.

The late hit-area fixture also had only a 16px gap to its focus button. The shared
hit-area owner correctly capped growth there at 8px. The test now asserts that cap,
then temporarily provides 24px space for the unchanged full-44px/10px-inset
expectations. The separate 8px-neighbor/4px-cap assertions remain intact; padding
is restored and coordinates are measured again. Shared hit-area production math,
contrast thresholds, suite budgets and retry policy are unchanged. Source/raster,
physical device, actual speech and parent review remain open. Current results are
recorded in `saved-contribution-recovery.json`.

## Original checkpoint

`src/switch/` renders a controlled native checkbox with switch semantics, a FieldLabel, and optional description and detached status. Disabled switches stay focusable, block activation, and are excluded from form submission. The track supports two sizes, and logical label placement and thumb movement mirror in RTL.

Sources at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `Switch/Switch.tsx` (`8e18e1cc587bfd8e0fbecbd83b676bec7d5185f0`) and its spec (`c3adfb5900f3758984b2c8117c24a97df4364b6d`). The showcase adapts the basic, description, and disabled arrangements. Drag and touch press behavior, async state, disabled-reason help, remaining catalog arrangements, and published visual parity remain open.

All five Rust checks and four Chrome suites passed. SSR verified label and description associations and disabled form markup. Chrome verified Space activation, restoration when the caller declines a change, disabled focus and form behavior, accessible name and checked state, and RTL thumb movement. The loading follow-up adds caller-owned `is_loading`. The native switch remains focusable and keeps its committed value, exposes `aria-busy`, and shows a decorative spinner. The local showcase simulates loading without running a request. The CSS bundle, all five Rust checks, and the Switch and showcase-navigation Chrome suites passed. Chrome verified that activation is blocked during loading and resumes afterward. The Spinner motion suite failed its style-recalculation assertion on both this branch and the unchanged `8ef9d0b` baseline. Async action integration, spoken output, and visual parity remain open; the checklist stays open.

The track hover follow-up ports the hover portion of pinned Switch FR9 and the forced-colors guard from FR11. On hover-capable devices, hovering the enabled row (including its label) mixes the shared hover tint into the off track at 5% and the on track at 15%. Disabled rows and forced-colors mode retain their untinted fills. This is CSS-only and uses the native input state; it does not change the Switch API or shared behavior.

The Switch browser suite checks both tints, clearing on pointer exit, disabled behavior, and preservation of the forced-colors fills. It was syntax-checked but not run in a browser for that follow-up. Formatting, bundle verification, and the focused Switch SSR test passed.

The press follow-up implements the FR9 track and thumb overlays with the shared pressed color and exit timing. Pressing the enabled, idle switch or its label paints both layers over the existing fills. Release and cancellation clear the press; reduced motion makes that immediate on fine-pointer devices and caps the coarse-pointer fade. Forced colors omit the overlay. The existing Switch renderer bridge observes pointer lifetime without capture, click suppression, synthetic activation, or writes to caller state. The shared press router's gesture activation policy is not used for this native checkbox.

FR6 also gets a polite loading announcement once per caller-owned `is_loading` period, via the shared announcer and `@astryx.switch.loading` message. The focused browser suite includes regressions for press paint/native label activation and the live region; it was syntax-checked but not run for that follow-up.

## Implementation follow-up

Compared against `Switch.tsx`, `Switch.doc.mjs`, `Switch.spec.md`, `useSwitchTouch.ts`, `switchTouch.ts`, and the five Switch templates at `476a3153417dbf75c565f7df05b0784e94ddd59e`.

- The native checkbox remains controlled by `value`. `SwitchChangeAction` takes the requested boolean after `on_change`; the requested state is shown and activation is blocked for the full lifetime of the future, even if the caller updates `value` before it finishes. On completion the latest caller value wins. `is_loading` is independent.
- `label_icon` forwards to FieldLabel. If both optionality flags are set, required wins. `onmounted`, `onfocus`, and `onblur` target the native input. A nonempty `disabled_message` attaches the shared Tooltip behavior to the row and describes the input. It positions relative to the row rather than using a separate input anchor as upstream does.
- The touch drag previews a direction-aware flip and commits through native checkbox activation on release. A tap still uses the browser's click. The switch reuses the shared half-gap hit-area watcher for the invisible coarse-pointer target. The Rust port keeps one thumb diameter per density to avoid resizing during drag. The private Rust touch owner now uses the pinned UIKit roles and shared native motion engines for thumb tracking/travel/lift, track-fill cross-fades, and lifted shadow. It preserves the existing 6px claim and full-border-box flip distance rather than adopting a new gesture policy. Opposite-fill reads keep the animated pseudo-elements alive; held fills use generation-checked rest callbacks. Reduced motion retains direct finger positioning and uses the engine's opacity transition for committed travel. Direct finger positioning remains active under reduced motion, as pinned FR15 requires. `tests/switch_reduced_drag.browser.mjs` covers LTR/RTL, on/off, a stationary hold, a return below the claim distance, and release/cancel cleanup without lift or autonomous travel. Before the repair the first tracking assertion measured 0px instead of the finger's 8px; the assertion and tolerance were retained. Pointer cancellation and vertical touch scrolling abandon the preview. The geometry helper supplies the pinned lift cap, minimum lift, and rubber-banded tracking target. This does not port the pinned spec's wider mouse/pen drag or no-click hold/slide-off fallback.
- The showcase now has all five named patterns, with the old RTL, disabled-form, managed-value, and loading cases kept for regression use.

## Rust touch-motion verification

The existing Switch and closure browser suites pass with the ghost-node detector replaced by observation of a real native thumb-opacity effect. The reduced-drag suite also passes: its initial measurement now waits for the preceding value-change animation to settle; all movement assertions, cases, and numeric tolerances are unchanged. Full native tests, strict native all-target Clippy, formatting, stylesheet/runtime checks, and native/minimal-WASM/showcase checks passed during this repair.

The additional motion suite now passes spring/tempo samples, minimum lift timing, mode changes, exactly one fade-out/fade-in pair per reduced release, density changes, disabling, removal, and its externally paused private-animation reversal assertion. That assertion and its tolerance are unchanged. The shared engine maps paused native elapsed time through the original bake and current track origins; live reads return the frozen pose and zero velocity, while explicitly timed queries remain analytic. Rebase starts from that frozen pose instead of elapsed wall time. The existing foundation/compositor/reduction suites pass, with added live-versus-explicit paused sampling assertions using the existing foundation tolerances.

Strict WASM lint remains blocked by 22 retained shared-runtime errors after reconnecting the source duration parser and indeterminate ProgressBar pulse formatter and reusing physical-spring tempo scaling. Determinate ProgressBar changes still use the full theme clock under every pointer. Full motion-parity, physical-device, and inventory acceptance are not claimed. These repairs close no inventory entry.

## Queue follow-up: track contrast and regression coverage

**Implementation changes (Switch:06–08).** Enabled off tracks now mix the shared surface and primary ink tokens (55% ink) rather than using the translucent gray token. The upstream gray was only about 1.55:1 against the light thumb and surface. On, disabled, and forced-colors fills are unchanged; enabled fills still receive the original 5%/15% hover mix and shared pressed overlay. An offline sRGB composition check for all three built-in themes in light/dark mode covers both states at rest, hovered, pressed, and pressed while hovered. The smallest modeled ratio is 3.04:1 (core dark, pressed on, track against thumb); the model compares against the thumb and the body, card, and generic surface tokens. Custom backdrops and transition frames are not covered by that result. Touch flip distance now uses the full track width, so the transparent border does not reduce the threshold. The disabled-reason tooltip stays a description of the input rather than also being attached to its enclosing row.

**Verification only (Switch:01–05 and Switch:09–13).** The existing API and five named examples already match the requested states and patterns; those examples were retained. New SSR assertions cover default and hidden-label markup and all three statuses with and without messages. The separate async showcase gives a repeatable pending, accept, and rollback sequence and exercises the mounted input and native focus/blur callbacks. The expanded browser suite has checks for that sequence and form data, disabled-reason hover/focus, thumb geometry and touch activation, the 44px target and midpoint limit, reduced-motion mouse/touch behavior, and computed contrast after hover and press paint. Run the SSR and browser suites, compare the five rendered examples with the catalog, and verify actual speech and physical touch on supported devices before closing entries.

**Blocked implementation:** None within this assignment. No Rust builds, SSR runs, browser runs, or shared stylesheet regeneration were performed; those checks are coordinator-owned. The checklist remains open.
