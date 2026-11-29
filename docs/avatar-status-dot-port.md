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
- The offline pin contains source, not rendered originals. Normal-theme visual comparison with those originals and manual screen-reader checks (including revisiting an avatar after a label change) remain open.

### Blocked implementation — AvatarStatusDot:03

Standalone labels and mounted Avatar name composition already work. Pinned Avatar reads a direct label during render and receives wrapped labels through commit callbacks without rerendering (FR4/PR1). Dioxus 0.7.10 does not expose unmounted component props from the `Element` status slot; the existing effect and cleanup instead schedule a parent render. `status_label` explicitly supplies the initial name in the current API. Automatic first-render composition and wrapped before-paint composition without a rerender remain open pending an approved slot-contract or renderer adaptation; see [Avatar's status name gate](avatar-port.md#status-name-gate).

## Other contract boundaries

The existing Rust API uses CSS class/style, native root attributes and `onmounted` rather than React `xstyle` and refs. SSR checks root identity, style/class merge, label precedence and reflected variant. Live `onmounted` forwarding is not verified here. The spec's FR6 gap remains: an unmatched custom variant emits its identifier and geometry without a safe baseline plate or mark. The port retains the pinned behavior; choosing a fallback needs a theming decision, not an invented paint rule. Avatar placement, identity and interactivity stay Avatar-owned.

The checklist remains open. PR #241's full CI and eleven integrated Chrome suites predate this follow-up. This queue ran no Rust build, browser, or preview and did not regenerate `assets/astryx.css`; the coordinator owns those checks and the generated bundle. Run the DOM, AX, and raster assertions on the integrator-owned full showcase preview under the shared browser lock:

```sh
SHOWCASE_URL=http://127.0.0.1:8123 node tests/avatar_status_dot.browser.mjs
SHOWCASE_URL=http://127.0.0.1:8123 node tests/avatar.browser.mjs
```
