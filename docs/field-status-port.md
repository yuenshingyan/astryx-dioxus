# FieldStatus checkpoint

`FieldStatus` renders a visible validation message. The attached box overlaps the control without intercepting pointer input; the detached box has a decorative status glyph. The control still owns `aria-invalid` and any description association. Custom variants and the deprecated `tooltip` identifier render a plain box, not a tooltip.

The FieldStatus-owned announcement hook writes on mount and message or severity changes, skipping empty messages. It uses the shared persistent writer: errors use its assertive channel, and warnings and successes use its polite channel. Under FieldStatus AR1 and [AST-086 FR4](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/docs/specs/AST-086-status-announcements/spec.md), an enclosing live region owns the visible message instead. FieldStatus checks that ownership both when queuing and before writing so it does not send a duplicate to the shared channel. The visible box does not acquire a live-region role. Native-dialog routing uses the existing fallback; the upstream modal announcement provider is not ported.

## Implemented in the showcase (04–06)

The pinned `FieldStatus.doc.mjs` places repeat-submit handling in the form, not in `FieldStatus`. The validation example compares the ordered current errors with the last submitted errors. The first failure mounts the field descriptions and makes no form announcement. An identical failed submit leaves the descriptions mounted, sends one count-and-first-error summary via `use_announce`, and moves focus to the first invalid input. A changed error set updates the descriptions without a repeat-submit summary.

`FieldStatusBasic` (**FieldStatus — Basic**) preserves the pinned pair of detached error/success messages and explains their use below checkboxes, switches, and custom controls. `FieldStatusShowcase` (**FieldStatus**) preserves the pinned detached error/warning/success stack and extends it with a control that cycles through attached feedback, as described by the upstream showcase metadata. The attached showcase control is demo-only.

## Verification only (01–03)

Compared the existing component, announcement hook, and catalog examples with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. The required severity and message props, optional description ID, default attached and explicit detached variants, and persistent live-region behavior were already implemented. No production component or CSS changes were needed.

The existing SSR test covers attributes and decorative glyphs; the Node bridge test covers urgency routing, empty and withdrawn messages, and enclosing live-region ownership. The expanded browser test covers both example titles, actual overlap, the decorative glyph, conditional mounts, type and message updates, enclosing log ownership, first vs. repeated submits, focus transfer to the first remaining invalid input, and forced colors. Rust and browser verification are for the coordinator. DOM writes cannot verify spoken output; manually check first/repeated submit speech and focus order in a screen reader, and compare both catalog presentations visually against upstream. Entry animation is not part of this assignment.

## Closure evidence — FieldStatus-closure-01

Reviewed the pinned component, hook, consumer documentation, and component spec at
`476a3153417dbf75c565f7df05b0784e94ddd59e`. Reviewed recovery notes and saved Git
result `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`; that commit changes Stack Toast
verification routing, not FieldStatus. Existing FieldStatus behavior was retained;
this closure adds tests only, not production or stylesheet changes.

- `field_status_closure` adds `all_severities_preserve_description_and_presentation_contracts`
  (all three severities, both variants, default attached, ID, message, glyph order,
  decorative accessibility, and no root live-region attributes) and
  `optional_id_and_empty_message_do_not_hide_the_description_root`.
- `field_status_announcement` now explicitly compares the sequence of message/type
  updates with expected assertive/polite writes, checks stale-message replacement,
  disconnected/missing roots, and retains enclosing-live-region suppression checks.
  These VM tests mock the shared writer boundary, not a browser or speech engine.
- `field_status.browser` additionally asserts persistent channel node identity and
  role/urgency, no focus move on first failure, two successive identical failed
  submissions each producing exactly one summary and no field writes, and unchanged
  description node identity. Existing assertions cover changed errors and focus to
  the first remaining invalid field. These assertions await coordinator execution.

Local checks: `node --test tests/field_status_announcement.mjs` passed (5 tests);
`node --check tests/field_status.browser.mjs`,
`rustfmt --edition 2024 --check tests/field_status_closure.rs`, JSON parsing of the
evidence file, and `git diff --check` passed.
Cargo and browser execution were intentionally not run per assignment. No device,
screen-reader speech, or braille output is claimed.

**BLOCKED — pinned appearance:** no reproducible upstream FieldStatus reference
captures and actual image-output comparison are available in this assignment.
The prerequisite is pinned upstream and port captures of attached/detached states
with matching theme, font, viewport, and engine, plus an executable pixel/image
comparison and coordinator execution. Existing overlap and glyph DOM assertions
prove layout/anatomy only, not visual parity. FieldStatus:02 appearance remains
open; the behavior assertions must not be used to close it.

## Contribution selection repair

The closure evidence declares only `field_status` as a browser suite.
`field_status_announcement` is a Node VM unit suite (`.mjs`), not a tracked
`.browser.mjs` suite; its five passing tests remain supporting evidence in the
requirement summaries and are run separately with `node --test`.
The staged evidence passes `verify_queue_contribution.py --list
--require-closure-evidence`, selecting Rust `field_status` and
`field_status_closure` plus browser `field_status`, without launching Cargo or
Chrome. No production behavior changed. The pinned-appearance blocker above
remains open.

## Closure evidence — FieldStatus-closure-05 (05–06 only)

Re-read `AGENTS.md`, recovery notes, and saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verification routing;
no FieldStatus work to recover). Compared the existing examples and component with
these pinned Meta Astryx sources at `476a3153417dbf75c565f7df05b0784e94ddd59e`:

- `packages/cli/assets/templates/blocks/components/FieldStatus/FieldStatusBasic.tsx`
  and `FieldStatusBasic.doc.mjs`;
- the same directory's `FieldStatusShowcase.tsx` and `FieldStatusShowcase.doc.mjs`;
- `packages/core/src/FieldStatus/FieldStatus.tsx`.

Both named examples already exist. The pinned Basic contains only a detached
error/success pair; checkbox/switch/custom-control usage is documentation guidance,
not three missing interactive demos. The pinned Showcase source contains only the
detached trio, while its metadata describes both variants. The port already adds
an attached-control cycle. No production, example, or stylesheet changes were needed.

Added focused assertions:

- Rust `field_status_closure` now renders the actual showcase module.
  `basic_recipe_preserves_pinned_detached_error_success_pair` checks the Basic
  section's guidance, detached count, error/success severities, exact text/order
  and icon-container count. `showcase_recipe_preserves_pinned_trio_and_initial_attached_control`
  checks its separate detached trio, exact messages, labeled attached input,
  change button, and initially absent attached message.
- Browser `field_status` compares each heading-delimited recipe's ordered
  `[severity, variant, message]` tuples independently. The `assertAttached` helper
  compares attached type/variant/text, absence of duplicate SVG, and control
  invalid/description attributes for warning, error, changed error, empty success,
  and success; withdrawal must remove both attributes. Existing overlap and
  decorative-glyph assertions remain. These are DOM/behavior checks, not image
  comparisons or spoken-output checks.

Local checks passed: `node --check tests/field_status.browser.mjs`,
`node --test tests/field_status_announcement.mjs` (5 tests),
`rustfmt --edition 2024 --check tests/field_status_closure.rs`, evidence JSON parsing,
and `git diff --check`. Cargo and Chrome/browser execution were intentionally not
run; the coordinator must execute declared Rust `field_status` and
`field_status_closure` suites and browser `field_status`. No service was started.

**BLOCKED — pinned appearance for 05–06:** reproducible pinned upstream and port
captures under matching theme, font, viewport, and engine, plus an executable
pixel/image-output comparison and coordinator execution, are still required.
No reference captures were available to compare; layout/DOM assertions cannot
close visual parity. No manual device, speech, or braille checks are claimed.
Parent closure remains with the coordinator.

### Integration assertion repair (05–06)

The coordinator's check at `ba98d773c94ce36d0ec98e3d34e48e62cad903a8`
reported both recipe SSR tests counting each severity twice. The existing detached
icon also carries `data-type`, so counting that attribute over the entire section
incorrectly counted icons as messages. Production rendering is unchanged.

The recipe assertions now select opening `div` tags with the exact
`astryx-field-status` class token, assert the message-root count and detached
variant, and compare severity order on those roots only. The new
`recipe_counts_ignore_nested_icon_severity_attributes` regression asserts that a
nested icon and a similarly prefixed content class cannot inflate those counts.
The Basic icon-container assertion and both recipes' text assertions remain.
Re-read the pinned Basic, Showcase and core source, saved result, and recovery
notes; no integration checkpoint was merged.

Repair checks: rustfmt check, browser syntax check, announcement Node tests
(5 passing), evidence JSON parsing, and `git diff --check` passed. Cargo and Chrome
were not run as instructed; the repaired SSR suite awaits coordinator execution.
The pinned-appearance prerequisite above is unchanged.

## Upstream example urgency outside assigned paths

The pinned doc illustrates an **assertive** form summary, but the port's public `use_announce` only sends polite action announcements. The demo uses the existing polite API. Requirement FieldStatus:04 asks for one
form-owned announcement via useAnnounce and does not specify its urgency; the
existing test explicitly expects the public API's polite channel. Exact parity
with the upstream example's assertive summary remains outside this assignment.
Adding an urgency-aware public hook without breaking existing callers would require `src/hooks/use_announce/mod.rs`, `src/hooks/use_announce/announce_transition.js`, and `src/lib.rs`. Field errors still use the existing assertive channel.

```sh
node --test tests/field_status_announcement.mjs
SHOWCASE_URL=http://127.0.0.1:8129 node tests/field_status.browser.mjs
```
