# AvatarStatusDot migration audit

## Pinned inputs

Audited Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. The supplied `AvatarStatusDot.tsx` (`8f4177c29864837815fbec80ac2f53f08d1a276a`) and spec (`4e202d1434ff13f84a4542df7b25c0468333e64c`) match the pinned Git tree. Also checked the core doc, unit tests, stories, Avatar implementation/tests and context definitions, BaseProps, slot/merge/theme utilities, Layout/HStack/Stack, and shared tokens against that tree. The CLI templates were verified as source, not as published screenshots:

| Template | TSX blob | Metadata blob |
| --- | --- | --- |
| AvatarStatusDotShowcase | `26f4a69fbcb9bc31527abb2feb3a35c35fb8e0d1` | `6ff3cbe2f8a5d8d7523dc2b426b4cd5a42f74912` |
| AvatarStatusDotVariants | `ad3b7c2aad407db279603af56ca4d97dfb2ad6e8` | `75fc8ee7e7a2ef671cf3482ad7ff6c25b8a505d0` |

## Checklist evidence

- **Size and icon:** public Avatar SSR exercises the 10/20/32px tiers with 1/2/4px surface borders, 12/18px replacement boxes, and the built-in mark at the small tier. A direct empty RSX slot now retains the built-in mark on larger dots too; an icon component that itself renders nothing still replaces it, as in the source. Existing colocated coverage checks the layer reset to the standalone 36px avatar context. The showcase includes a separate three-tier icon example.
- **Showcase and Variants:** both render through public Avatar's status slot, with the original names, labels, order, XL sizes, centered HStack and shared spacing step 4 (1rem). Focused SSR renders the actual showcase module. These checks close the two template composition items, not rendered visual parity or the dependencies' own migrations.
### Implemented — AvatarStatusDot:01

Reused the saved forced-colors rule from `0991d5f`. The pin has no such override. In forced colors the filled plates and ring ink use `CanvasText`; the hollow plate, separating rim, and minus ink use `Canvas`. This keeps the browser from collapsing the three built-in shapes into one plate without changing normal theme paint or custom variant rules. Caller-supplied replacement marks must still differ by status. The existing default success plate, Neutral-theme tokens, 1/1.5/2px stroke widths and 75% minus span match the source and are unchanged.

### Verification only — AvatarStatusDot:01 and :03

- PR #241 checked small-tier computed Neutral light/dark paint, large-tier glyph metadata, custom-icon geometry, and AX names for standalone dots and the Variants row. Both named templates were already present and retain their pinned composition.
- The supplemental shape row exercises every built-in variant at all three tiers. `tests/avatar_status_dot.browser.mjs` now checks forced-color paint and samples the rendered fill, ring and minus in LTR and RTL. It also checks composed AX names and absence of exposed avatar descendants in both named rows. `tests/avatar.browser.mjs` checks the wrapped label in AX after rename, removal, and remount. These added browser assertions await the coordinator's run; they do not establish manual speech or normal-theme visual parity.
- That follow-up did not compare normal-theme rasters. Manual screen-reader checks (including revisiting an avatar after a label change) remain open.

### Raster comparison — AvatarStatusDot:01

`tests/avatar_status_dot_closure.browser.mjs` generates two matching-size Chrome captures at 1× for each of Neutral light and dark. One contains an isolated HTML/CSS/SVG lowering of the pinned plate and glyph; the other contains the live showcase dots in the same integer-aligned capture grid. The reference takes its geometry and marks from `AvatarStatusDot.tsx` above, `--radius-full` from `packages/core/src/theme/tokens.stylex.ts` (`ec6ecd40da08501602ad730274d028d79640a1c9`), and its colors from `packages/cli/assets/templates/themes/neutral/{neutralTheme.ts,neutralPaletteRefs.generated.ts}` (`69b053e64622468f34212b9b3b7dc274c8f38947`, `878eac928e05df3c3109ec18d0f07afbaaacb1c4`). Those blobs were checked at the pin; the test does not fetch them or use the port's CSS for the reference.

The suite checks reference center pixels, then compares every RGBA channel, including the rims and antialiased strokes, for the omitted `success` prop, `neutral`, and `error` at all three tiers. This isolates the variant paint, not Avatar placement or a full Storybook page. With forced colors active it instead samples the live pixels for a contrasting fill and hollow center, ink at the top and side of the ring, and a horizontal minus with fill above and below. This is a legibility assertion, not a parity comparison: the upstream pin has no forced-colors override.

Run `SHOWCASE_URL=http://127.0.0.1:8123 node tests/avatar_status_dot_closure.browser.mjs` on the coordinator's shared Chrome and showcase preview. This assignment checked JavaScript syntax, evidence selection, bundle consistency, and the assertions against synthetic pixel mutations; the capture comparisons and Rust suite await the coordinator.

### Blocked implementation — AvatarStatusDot:03

Standalone labels and mounted Avatar name composition already work. Pinned Avatar reads a direct label during render and receives wrapped labels through commit callbacks without rerendering (FR4/PR1). Dioxus 0.7.10 does not expose unmounted component props from the `Element` status slot; the existing effect and cleanup instead schedule a parent render. `status_label` explicitly supplies the initial name in the current API. Automatic first-render composition and wrapped before-paint composition without a rerender remain open pending an approved slot-contract or renderer adaptation; see [Avatar's status name gate](avatar-port.md#status-name-gate).

## Other contract boundaries

The existing Rust API uses CSS class/style, native root attributes and `onmounted` rather than React `xstyle` and refs. SSR checks root identity, style/class merge, label precedence and reflected variant. Live `onmounted` forwarding is not verified here. The spec's FR6 gap remains: an unmatched custom variant emits its identifier and geometry without a safe baseline plate or mark. The port retains the pinned behavior; choosing a fallback needs a theming decision, not an invented paint rule. Avatar placement, identity and interactivity stay Avatar-owned.

The checklist remains open. PR #241's full CI and eleven integrated Chrome suites predate this follow-up. This queue ran no Rust build, browser, or preview and did not regenerate `assets/astryx.css`; the coordinator owns those checks and the generated bundle. Run the DOM, AX, and raster assertions on the integrator-owned full showcase preview under the shared browser lock:

```sh
SHOWCASE_URL=http://127.0.0.1:8123 node tests/avatar_status_dot.browser.mjs
SHOWCASE_URL=http://127.0.0.1:8123 node tests/avatar.browser.mjs
```
