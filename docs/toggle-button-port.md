# ToggleButton standalone checkpoint

`src/toggle_button/component.rs` delegates activation, sizing, elevation, loading, disabled behavior, and tooltips to Button. A standalone toggle requests the next pressed state synchronously with the original click event; `prevent_default` skips the optional `pressed_change_action`. The action runs through Button even without a change callback. Each accepted re-click reverses the optimistic intent without canceling the earlier work. Until all pending work settles, the latest intent controls `aria-pressed` and the pressed visuals; afterward the caller's value controls them again. A value-bound group member instead uses the group's selection and never invokes its own change callback or Action.

Compared against `ToggleButton.tsx`, `ToggleButton.test.tsx`, `ToggleButton.spec.md` and `ToggleButton.doc.mjs` at `476a3153417dbf75c565f7df05b0784e94ddd59e`. Explicit size wins over group size, with a medium fallback, and elevation passes through to Button. The Rust port follows the assigned API doc where it differs from the pinned runtime: an `icon` with no children implies icon-only, and an icon-only toggle uses `label` for its tooltip unless explicitly overridden. Supply children to show visible text beside an icon. The checked-in pressed and forced-colors paint, the pressed icon fallback and the semibold width reservation are unchanged.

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

## Verification boundary

`cargo test --offline --locked --test toggle_button --test toggle_button_group`
passed all three focused tests, including SSR of the actual showcase's six patterns
and their initial states. The earlier standalone checkpoint verified Chrome
keyboard activation, width reservation, focus and forced-colors paint. Browser
and full-suite checks were not rerun; the separate WASM showcase check timed out
waiting for the shared Cargo slot.

Cargo/SSR and browser checks were not run for the Action and tooltip update. Verify standalone callback order and cancellation, callback-only and Action-only behavior, rapid and out-of-order settlement, value-bound group suppression, size/elevation inheritance and overrides, disabled/loading states, stable names and tooltip overrides, icon swap and spinner feedback. The pinned spec also flags the hidden label copy as an implementation gap; replacing it is outside this checklist's assigned requirements.

A source-token calculation on core light/dark body and surface backdrops included rest, hover and active overlays on both selected and unselected buttons. The minimum ratio was 6.93:1 for default inherited ink (label, icon and spinner) and 3.50:1 for the focus outline against the surrounding backdrop. The resting selected fill differs from unselected by only 1.19–1.34:1, and the unselected ghost background has no visible boundary. That paint does not meet the conditional 3:1 requirement if it is the only selection cue (e.g. an icon-only toggle with unchanged artwork), or if an edge is needed to identify the control. No palette change was made. Rendered contrast across supported themes, caller-colored essential icons, forced colors, published visuals, and manual assistive-technology verification remain open.
