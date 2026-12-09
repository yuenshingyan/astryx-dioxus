# ToggleButton standalone checkpoint

`src/toggle_button/component.rs` delegates activation, sizing, elevation, loading, disabled behavior, and tooltips to Button. A standalone toggle requests the next pressed state synchronously with the original click event; `prevent_default` skips the optional `pressed_change_action`. The action runs through Button even without a change callback. Each accepted re-click reverses the optimistic intent without canceling the earlier work. Until all pending work settles, the latest intent controls `aria-pressed` and the pressed visuals; afterward the caller's value controls them again. A value-bound group member instead uses the group's selection and never invokes its own change callback or Action.

Compared against `ToggleButton.tsx`, `ToggleButton.test.tsx`, `ToggleButton.spec.md` and `ToggleButton.doc.mjs` at `476a3153417dbf75c565f7df05b0784e94ddd59e`. Explicit size wins over group size, with a medium fallback, and elevation passes through to Button. The Rust port follows the assigned API doc where it differs from the pinned runtime: an `icon` with no children implies icon-only, and an icon-only toggle uses `label` for its tooltip unless explicitly overridden. Supply children to show visible text beside an icon. The pressed icon fallback and semibold width reservation are unchanged.

## Named showcase patterns

Compared `examples/showcase/toggle_button.rs` with the component, API doc, spec,
and all six template/metadata pairs at Meta Astryx
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The upstream files were hashed as Git
blobs and matched against the pinned tree manifest. Template source hashes:

| Pattern | Blob | Showcase coverage |
| --- | --- | --- |
| Showcase | `8bb76dda53de889a89cbc049a70dd930d4a2113e` | Favorite off, Bookmark on, labeled Notifications off |
| Color | `e23a1105f0a2d3a8ee626aa9f5021eca095e0638` | Five formatting actions and four independently controlled reactions |
| Group | `159ca8097155fb24462c65de4bc2a0151bd8e622` | Single view picker starting at List and multiple formats starting at Bold |
| Icon Swap | `8037f839f37e4223f15afd040c5472d078407837` | Outline/solid star and bookmark plus bell/bell-slash |
| Label | `5b0589bfb9b977eb1407d629d828437b67f6e805` | Visible/Hidden text and artwork, plus independent Filter and Nearby choices |
| States | `fda53de8b7c3d7073cc2fcc5824fec23ffcdc235` | Labeled and icon-only forms in default, pressed, disabled and loading states |

The showcase uses local SVG artwork instead of Heroicons and existing text-palette
tokens for the three reaction hues whose upstream icon tokens are absent. The
icon-only mute control keeps a stable name across activation; the Label example
keeps the name `Visible` while its visible text changes. The Group template in
this section is distinct from the [ToggleButtonGroup showcase](toggle-button-group-port.md).

## Selection contrast (ToggleButton:07)

The upstream selected overlay alone differs from the resting unselected
surface by only 1.19–1.34:1 in Core. Pressed icon-only and loading buttons now
also draw a two-pixel inset selection border using the button's foreground.
The cue does not depend on the caller changing the icon and does not replace
Button's focus outline or elevation. Labeled, non-loading toggles keep the
upstream label weight cue. Forced colors still uses `Highlight` and
`HighlightText`. Unselected toggles remain ghost buttons: their visible label,
artwork, or spinner identifies the control, not an edge. Caller-supplied
essential artwork and custom theme colors still need contrast checks in context.

A source-token audit of the checked-in Core, Astryx and Neutral palettes on
light/dark body and surface backdrops included resting, hover and active paint
in both pressed states. Minimums: **6.93:1** for inherited label/icon/spinner
ink, **6.93:1** for the inset cue against both the pressed fill and matching
unpressed paint, **3.50:1** for the focus outline against the backdrop, and
**3.01:1** for the Neutral showcase's caller-selected icon colors. These are
source calculations, not rendered or forced-colors measurements.

## Verification boundary

**Verification only:** The existing implementation covers ToggleButton:01–06;
no Action, Button, or group behavior was reimplemented. The six named examples
remain in place. The showcase now exercises icon-only inference and has a
separate Action demonstration with manually released requests. New SSR assertions
cover size/elevation, icon fallback, name, and tooltip markup. The browser script
covers keyboard activation, label emphasis, the automatic tooltip, the inset cue,
callback order and cancellation, Action-only rollback, re-click and out-of-order
settlement, the spinner, and value-bound group ownership. The historical focused
SSR and keyboard/forced-colors checks predate these changes. Focused `rustfmt`,
`node --check`, `git diff --check`, and the source-token calculation ran locally.

**Deferred to coordinator:** Regenerate `assets/astryx.css`, then run the shared
Rust checks and `node tests/toggle_button.browser.mjs` against the rebuilt showcase.
Rendered contrast, published visual comparison, and manual assistive-technology
verification remain open. The pinned spec's hidden label copy issue is outside
ToggleButton:01–07.

## Closure-05 follow-up (requirements 05–07)

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
and `docs/queue-recovery.md` before adding tests. Existing production behavior
already implements the assigned label modes, icon swap/fallback, emphasis and
spinner; no production or stylesheet changes were made.

Re-read the pinned upstream runtime, API doc and spec. Downloaded files were
verified as Git blobs against the tree for
`476a3153417dbf75c565f7df05b0784e94ddd59e`:

- `ToggleButton.tsx`: `42ef476a81a8dfa12bf559e649d09131d17cf5c3`
- `ToggleButton.doc.mjs`: `38512544bef75c896b21600a80f0bee936c113c3`
- `ToggleButton.spec.md`: `c0a99d41f63a08a1d83bf32f026568d48b9d9fbe`

`tests/toggle_button_closure.rs` adds assertions for stable required names with
changing visible children, inferred icon-only rendering, default icon fallback
in both pressed states, and named busy/spinner markup. Existing
`size_elevation_and_label_modes_are_reflected` covers labeled icons, explicit
icon-only suppression of children and explicit versus automatic tooltip markup.
Existing `toggle_button.browser` measures emphasis/width, checks the automatic
popover text, the icon swap, stable AX names and an Action-pending spinner.

`tests/toggle_button_closure.browser.mjs` adds final computed-paint contrast
comparisons for the visible enabled Neutral showcase: labels >= 4.5, essential
icons/spinner arcs >= 3, selected inset boundaries against fill and surround >= 3,
and focus outlines against the surround >= 3. It forces rest, hover, active and
focus-visible pseudo-states and composites solid alpha backgrounds/overlays.
Unsupported non-solid paints fail rather than being silently ignored. Disabled
samples are excluded. Label weight supplies the labeled selected-state cue;
unselected controls are identified by text/artwork, not a ghost edge. This is a
computed-paint audit, not raster sampling, full theme coverage, or visual parity.

Local checks: standalone rustfmt, `node --check` and `git diff --check` passed.
Rust execution and Chrome execution were deliberately not run, per assignment;
the coordinator must run `toggle_button`, `toggle_button_closure` and their
browser suites against a rebuilt showcase before interpreting assertions as
passing evidence.

**BLOCKED — pinned appearance:** no reproducible pinned ToggleButton reference
captures with viewport, DPR, theme, font and state metadata were recovered.
Provide those captures (or a runnable pinned reference plus an approved capture
procedure) and allow coordinator browser execution so an actual raster comparison
can be added and run. DOM/computed-style assertions do not close visual parity.
No device checks or spoken-output verification were performed.
