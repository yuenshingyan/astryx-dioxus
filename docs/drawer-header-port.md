# DrawerHeader checkpoint

## DrawerHeader-closure-09 (requirements 09–10)

Reviewed project instructions, both port notes, recovery notes and saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast tooling only).
Read `Drawer/DrawerHeader.tsx` and both assigned template `.doc.mjs`/`.tsx`
pairs directly from Meta Astryx pin `476a3153417dbf75c565f7df05b0784e94ddd59e`.
The existing implementation already renders status before Close and calls the
caller with `false`; no production, showcase or CSS changes were necessary.

Extended executable browser suite `drawer_header`:
- **09:** Existing subtitle, success status, DOM order and readiness assertions
  now also require visible, nonzero status/Close rectangles, status to the left
  of Close in this LTR example, and one end-slot button.
- **10:** After existing keyboard dismissal, reopen both controlled examples,
  require visible Close and center-point hit testing, then dispatch pointer
  press/release on Close. Require controlled `data-open=false`, removal from
  modal presentation and launcher focus restoration again.

Existing Rust suite `drawer_header` covers optional Close and the named native
button/tooltip (`close_is_optional_and_title_is_a_level_two_heading` and
`close_uses_a_named_native_button_and_matching_tooltip`).
Cargo and Chrome were not run, as instructed; coordinator execution is required.
No manual device or spoken-output checks are claimed. Parent closure remains
with the coordinator.

**BLOCKED (pinned appearance):** Reproducible captures of both pinned templates
with viewport, theme, font and direction metadata, plus an executable comparison
against Rust-rendered captures, are prerequisites. No such references were
available; DOM visibility/geometry assertions do not establish visual parity.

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

## DrawerHeader-closure-05 follow-up (requirements 05–08)

Reviewed `AGENTS.md`, both Drawer port notes, recovery notes, and saved commit
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (queue tooling only). Re-read
`Drawer/DrawerHeader.tsx`, `Drawer/DrawerHeader.doc.mjs` and the
`DrawerHeaderShowcase.doc.mjs`/`.tsx` template pair from Meta Astryx pin
`476a3153417dbf75c565f7df05b0784e94ddd59e` through raw GitHub URLs.
The implementation already supplies the assigned behavior; no production or
stylesheet changes were made.

- Existing executable browser suite `drawer_header` covers single insets,
  parent-owned naming/focus, controlled keyboard Close and both inline examples.
- New Rust suite `drawer_header_closure` renders the actual showcase module.
  `structured_showcase_renders_title_subtitle_close_and_body_without_an_overlay`
  asserts ordered slots/body, one named Close, divider and panel width budget;
  `inline_host_example_keeps_location_and_badge_without_a_close_action` checks
  the host/location/Badge order and absence of Close and focus ownership markup.
- Extended `drawer_header` browser assertions check the structured preview's
  title/end adjacency, Close glyph, body, square corners and absence of a dialog.
  Clicking the sample Close must leave the preview present and both real drawers
  closed. This intentionally inert callback matches the pinned template.

Validation: standalone rustfmt, `node --check tests/drawer_header.browser.mjs`,
JSON parsing and `git diff --check` passed. Cargo and Chrome were not run, per
assignment; the coordinator must execute Rust suites `drawer_header` and
`drawer_header_closure`, and browser suite `drawer_header`.

**BLOCKED (pinned appearance):** No reproducible rendered reference captures
were available for these examples, and no raster parity is claimed. Closure
requires captures of the pinned examples with recorded viewport, theme, font and
direction, plus an executable comparison against Rust-rendered captures. The DOM,
computed-style and source checks above are not substitutes. No manual device or
spoken-output checks were performed. Parent closure remains with the coordinator.

## DrawerHeader-closure-03 recovery review

Reviewed the saved result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`
(which changes Stack Toast queue verification, not DrawerHeader) and
`docs/queue-recovery.md` before extending coverage. Re-read the pinned
DrawerHeader and DialogHeader sources directly at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Production code is unchanged:
the existing inheritance and compensation branches match DrawerHeader upstream.

- `divider_overrides_both_layout_defaults_and_inherits_when_omitted` checks
  all nine combinations of omitted/false/true divider and Layout default.
- `end_compensation_overrides_the_close_button_default` checks each explicit
  axis and automatic compensation with and without Close, with caller end content.
- `compensation_does_not_create_an_empty_slot_and_applies_to_close_only_slots`
  adds all four modes without caller end content: no slot without Close, and
  exactly one named Close button with the expected compensation when present.
- Existing executable browser suite `drawer_header.browser` compares computed
  physical margins for every mode in LTR/RTL and the automatic Close case.
  These are CSS behavior assertions, **not a raster/reference comparison**.

Validation for this assignment: standalone rustfmt, Node syntax check, and
`git diff --check` passed. No Cargo or browser execution was performed, as
requested; the coordinator must run the Rust and browser suites named
`drawer_header` (the browser file is `tests/drawer_header.browser.mjs`).

### Integration evidence-name repair

Corrected the evidence report's browser suite name from `drawer_header.browser`
to `drawer_header`: the verifier appends `.browser.mjs` itself. No production
code or assertions changed. `python3 scripts/verify_queue_contribution.py
--require-closure-evidence --list` selects Rust `drawer_header` and browser
`drawer_header` successfully. `git diff --check` also passed. Cargo and Chrome
were not run; execution remains with the coordinator.

**BLOCKED:** The DialogHeader explicit-true contrast in DrawerHeader:03
contradicts the pinned source (both headers forward the optional divider).
Closure needs a corrected requirement or an approved alternative upstream pin;
no DialogHeader API or production behavior was changed. Pinned visual parity
also remains unverified: reproducible pinned reference captures and an executable
output comparison are prerequisites for any appearance claim. No manual device
or spoken-output checks are claimed.
