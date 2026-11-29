# Dialog queue evidence (agent-03)

Compared the existing native Dialog and saved work in `d352d68` with the
[Dialog source and English API](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/Dialog)
and the [seven templates](https://github.com/meta/astryx/tree/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Dialog)
at Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`.

## Implemented

- **Dialog:04–05:** Standard surfaces clamp to their containing width and the
  dynamic viewport's spacing-token gutters. The existing `400px` and `75dvh`
  defaults are retained. Fullscreen uses a fade and a safe-area fallback when
  neither the caller nor the theme overrides padding. Padding uses the existing
  spacing scale; `None` leaves the choice to the theme, including for a direct
  Layout, while zero is an explicit override.
- **Dialog:06:** The Dialog renderer accepts a `DialogPosition` with optional
  logical `start`/`end` and block `top`/`bottom` fields. CSS handles direction;
  no position centers the native modal. Fullscreen and inline ignore offsets.
  The named export is blocked below.
- **Dialog:07:** Caller-marked autofocus takes precedence over the DialogHeader
  title. Dialog owns focus for its composed header (including suppressing its
  mount focus in inline mode). Initial and returned programmatic focus account
  for input modality without blurring text-entry controls. Reduced-motion
  touch uses a 200 ms fade; mouse uses no animation. Native `showModal()` still
  owns page inertness.
- **Dialog:08–12, 14:** The showcase adds opt-in adaptive profile editing,
  irreversible confirmation, inline/modal form editing, fullscreen documentation,
  scrollable terms, and required ownership transfer. The adaptive example uses
  BottomSheet only by opt-in at `max-width: 1024px`, coarse primary pointer, and
  no hover, or by explicit override. Standard Dialog and AlertDialog do not
  adopt the adaptive policy. The examples use the existing controlled API.

## Verification only

- **Dialog:01, :02, :03 (controlled and inline), :13:** The standard/fullscreen
  variants, purpose options, controlled native modal and inline preview, and
  basic header/body/close showcase already existed. Dismissal policy is
  unchanged: the English table says Form protects after interaction; the
  pinned implementation allows backdrop dismissal only for Info, so Form
  also protects before any interaction. Required consumes Escape and backdrop.
- The SSR and Chrome tests were added or extended but not run. Verify modal
  focus rings and restoration across engines, RTL placement, safe areas on
  devices that report them, sizing/scrolling, reduced motion, adaptive media
  and override, and visual parity of the seven examples during integration.
- Ran focused `rustfmt`, JS syntax parsing, and `git diff --check`. Rust builds,
  browsers and the generated CSS bundle are deferred to the coordinator.

## Blocked

- **Dialog:03 (imperative):** `src/lib.rs` is outside the assignment and its
  `dialog` module is private. The saved implementation in
  `d352d68:src/dialog/use_imperative_dialog.rs` needs to be integrated with a
  root export before callers can render the hook's element; no unused hook or
  substitute API was committed.
- **Dialog:06 (named public type):** `src/lib.rs` needs to re-export
  `DialogPosition` alongside the existing Dialog API after the type is exposed
  from `src/dialog/mod.rs`.
