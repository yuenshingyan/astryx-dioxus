# ToggleButton standalone checkpoint

`src/toggle_button/component.rs` delegates activation, sizing, elevation, loading, disabled behavior, and tooltips to Button. The caller owns the pressed state. The toggle emits the next state with the original click event; a caller click handler can cancel the request. The component owns `aria-pressed`, swaps the icon, and reserves label width at semibold weight. In forced colors the pressed surface uses Highlight and HighlightText.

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

The parent checklist remains open. `pressedChangeAction` needs a public API
extension and Button-backed optimistic pending state, interruption and callback
cancellation, including action-only and group suppression cases. The API doc's
automatic icon-only and label-tooltip behavior conflicts with the pinned component
and spec, where icon-only is explicit and the label does not create a tooltip;
resolve that conflict before checking the combined content row. The spec also
calls out the hidden label copy as an implementation gap. Size/elevation overrides,
member ownership, disabled/loading/icon-only states and label/icon/spinner behavior
still need complete contract verification. The documented contrast matrix,
published visual comparison, and manual assistive-technology checks remain open.
