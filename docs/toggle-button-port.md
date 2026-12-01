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
