# DrawerHeader checkpoint

`src/drawer/drawer_header.rs` composes LayoutHeader, a native level-two Heading, optional subtitle and action slots, and an icon-only ghost Button when a close callback is provided. The button requests `false`; the surrounding surface owns its name, dismissal, and focus. End-slot compensation uses logical edges and defaults to both axes when a close button is present.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `Drawer/DrawerHeader.tsx` (`2486f5db193f3aa07ad739625c086d456a519413`), `DrawerHeader.doc.mjs`, its spec (`b4d7b0faff26116d608c7a8967c298a6f52491d3`), and the three catalog template pairs in `packages/cli/assets/templates/blocks/components/DrawerHeader/`.

The close button uses the scoped `@astryx.dialog.close` message for both its
name and tooltip. A nonblank `close_label` remains authoritative, including an
explicit `"Close"`; a missing or blank translation falls back to `"Close"`.
DrawerHeader still does not name the Drawer, move focus, or own open state.

The pinned compensation rule is reflected in the existing stylesheet:
`--spacing-2` is subtracted on the logical inline-end edge, both block edges,
or all three edges, as selected by the end slot's attribute. The header row
adds no padding of its own; the inset and divider come from LayoutHeader.
This is source and authored CSS evidence, not measured inset geometry.

The earlier checkpoint passed the five standard Rust checks and recorded Chrome
AX evidence for the heading and close button, keyboard close, divider reflection,
and RTL compensation. Those checks predate the localized-name change. The focused
follow-up covers SSR name and tooltip markup, slot order and empty slots, divider
inheritance and compensation attributes, and separate end-slot and close buttons.
SSR is markup evidence, not a browser DOM or AX audit.

## Named examples (DrawerHeader:06–10)

| Source | Showcase |
| --- | --- |
| Inline **With close button** and `DrawerHeaderWithCloseButton.doc.mjs` | One runnable controlled `Details` Drawer shared by both patterns. The launcher keeps the example closed on page load; the Layout header's close action uses the same state callback as the Drawer. |
| Inline **With subtitle and end content** | Standalone header with `web-prod-04`, `us-east-1`, and a `Healthy` Badge, without a close action. |
| `DrawerHeaderShowcase.doc.mjs` | Square 360px-wide preview panel with `Host details`, subtitle, divider, and a sample close glyph. The sample close is intentionally inert, as upstream: there is no overlay to close. |
| `DrawerHeaderSubtitleEndContent.doc.mjs` | Controlled host Drawer with status before Close and the readiness summary. It uses an explicit Drawer label distinct from the heading, a caller-marked focus target, and a 12px inset to demonstrate the parent contracts. |

## Verification only (DrawerHeader:03–05)

- **03:** No DrawerHeader behavior change needed. The SSR matrix checks omitted and
  explicit divider values against unset, false, and true Layout defaults.
- **04:** No compensation behavior change needed. SSR checks the attribute mapping
  with and without Close. The browser test checks automatic compensation on the
  showcase and the computed margins of all explicit modes in LTR and RTL.
- **05:** No focus or padding behavior change needed. The browser test checks real
  Drawer/Layout geometry at 16px and 12px, divider paint and body spacing collapse,
  accessible name and heading, entry focus on the Drawer fallback or the caller's
  marker (not the title), and keyboard Close updating controlled state and restoring
  focus to the launcher. It also checks the example content and status/close order.

## Blocked checklist claim

**03 (DialogHeader contrast only):** The pinned upstream
`packages/core/src/Dialog/DialogHeader.tsx` forwards `hasDivider` unchanged to
`LayoutHeader`, exactly like DrawerHeader; it does not default to `true`. The
local DialogHeader does the same. Changing it would be incorrect for the pin and
outside this assignment (`src/dialog/dialog_header.rs`).

The SSR and browser tests were not run for this follow-up. Rendered comparison
with the pinned examples (including narrow and RTL views) and spoken
assistive-technology checks remain open. The migration checklist is unchanged.
