# RadioList: caller-owned controls

`src/radio_list/` composes Field with a named radio group. Use [RadioListItem](radio-list-item-port.md) with a caller-controlled value and callback, or supply caller-owned native radios. Explicit `is_required` enables native validation on RadioListItem, whereas a FormLayout default only affects group ARIA.

Source: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`, `RadioList/RadioList.tsx` (`929627caeee7921dca6c57e03adb9bd9a42b51c1`), its spec (`3e8c21b2246a669932098036edf71e5f70c49440`), and the notification and horizontal layout arrangements. Disabled reasons and all five catalog arrangements were compared against the same revision for the checklist follow-up below.

The initial port passed all five standard Rust checks and four Chrome suites. SSR verified name and description references and required and invalid semantics. Chrome verified accessibility-tree naming, layout, and native arrow-key navigation. Published visual parity and spoken output were not verified.

## Group disabled semantics follow-up

Verified the local source and spec blobs against the pinned upstream tree. Following FR5/FR8 and the pinned implementation, `is_disabled` forces `aria-disabled="true"` on the radiogroup. Otherwise, a caller's `aria-disabled` (boolean or text) is forwarded; with neither input the attribute is omitted. Caller-supplied ARIA alone does not disable native radios. `RadioListItem`, form names, and native selection and keyboard behavior are unchanged; caller-owned controls remain caller-owned.

Focused SSR coverage checks attribute precedence, omission, and the native disabled state. That follow-up had no new browser verification.

## Controlled form reset

FR2 and FR3 make the caller's value the source of truth. A native form reset restores each radio's `defaultChecked` without firing `change`, so it could leave the native selection and submitted value out of sync with the controlled row. RadioList now observes reset on its containing form and reuses deferred checked-state reconciliation. To clear the controlled selection on reset, update the group value in the form's reset handler. The group does not cancel the native reset, move focus, emit a selection request, or reconcile unmarked caller radios and nested radiogroups.

`node tests/radio_list_sync.mjs` verifies scheduling, ownership, and cleanup at the controller boundary. The browser suite also exercises native reset, subsequent form data, retained focus, and no synthetic change on the Size form fixture.

## Checklist implementation

Reused saved RadioList work from `dc6cf83` after checking `RadioList.tsx`, `RadioListItem.tsx`, `RadioListReasonContext.ts`, `RadioList.doc.mjs`, `Field/fieldParts.ts`, the radio indicator, and all five templates at the pinned revision.

- **03:** Optional takes precedence over required for the label marker, group ARIA and native validation.
- **06:** The group reason appears on hover and keyboard focus and describes both the group and its radios. Only otherwise enabled items remain focusable via `aria-disabled`. They keep their native grouping while detached from the form, so disabled choices cannot be submitted. The group cancels activation and restores checkedness on a native change that cannot be canceled. Individually disabled items remain natively disabled.
- **07:** `container_class`/`container_style` target the field shell and are ignored in InputGroup and horizontal-label layouts. `control_class`/`control_style` target the group, not the inputs. Existing `class`/`style` still target the field for compatibility. The local radio styles strengthen the enabled circle edge and add a pressed tint without changing standalone indicators or introducing custom keyboard navigation.
- **08–12:** The showcase includes the pinned horizontal Size row, pricing with end content, notification showcase, helper-text arrangement, and required validation that clears when a choice is made.

## Verification-only

- **01, 02 (behavior), 04, 05:** Existing orientation and sizing, controlled one-of-N items, label/help/status/width wiring, and form naming remain in place. Both sizes are now exposed on the group for styling; a blank explicit name falls back to the generated name so grouping is maintained.
- Local checks: `node tests/radio_list_sync.mjs`, browser-script syntax, `rustfmt --check` on changed Rust sources, and `git diff --check`. Static sRGB contrast for shipped core, Astryx and Neutral light/dark body, surface and card tokens is at least 5.64:1 for the unselected edge against the backdrop, 3.50:1 for selected fill against the backdrop and 3.41:1 for the dot against the fill. This is not a raster check and does not cover custom colors.
- Coordinator verification pending: Rust/SSR, generated `assets/astryx.css`, and `SHOWCASE_URL=… node tests/radio_list.browser.mjs` for templates, native form/keyboard behavior, group reasons in Chrome AX, and computed circle contrast. No local browser, build, upstream visual replay, or spoken-output check was run.

## RadioList-closure-01 verification follow-up

Reviewed `AGENTS.md`, both radio port notes, `docs/queue-recovery.md`, and the
saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (that commit itself
only repairs the StackToast verifier). Re-fetched the pinned RadioList source
and spec at `476a3153417dbf75c565f7df05b0784e94ddd59e`; their Git blob hashes
match `929627caeee7921dca6c57e03adb9bd9a42b51c1` and
`3e8c21b2246a669932098036edf71e5f70c49440`. Existing behavior covers the
assigned state rendering; no production or showcase changes were needed.

Focused SSR suite `radio_list_closure` adds:

- `omitted_flags_are_false_and_default_layout_is_vertical_medium`: omitted
  flags, default orientation/size, group label reference, native radio type,
  and exactly the controlled Express choice checked.
- `both_orientations_and_sizes_propagate_to_every_control`: all four
  orientation/size pairs and inherited size on both painted rows.
- `hidden_disabled_required_and_optional_flags_resolve_consistently`: all 16
  combinations of hidden label, disabled, and required/optional flags; label
  reference retained, native disabled/required matches group ARIA, and optional
  takes precedence over required without rendering both markers.
- `all_status_types_with_and_without_messages_keep_help_and_width_on_field`:
  warning/error/success with and without messages, only error invalid, exact
  description-reference counts and existing targets, tooltip name/content,
  message severity and placement after the group, and width on the Field rather
  than the group/input.

Existing suites `radio_list` (SSR) and `radio_list` (browser) remain declared.
The browser suite compares computed column/8px and row/20px layouts, selects
through native arrow keys with exactly one checked radio, verifies controlled
checked-state reflection, and tests required validation clearing. These are
behavior/layout assertions, not visual parity comparisons.

Passed locally: `node tests/radio_list_sync.mjs`, browser syntax validation,
standalone `rustfmt --edition 2024` on the new test, and `git diff --check`.
Cargo and Chrome were not run, as instructed; all SSR and browser execution is
coordinator-owned. No manual device or spoken-output check is claimed. Evidence:
`docs/closure-evidence/RadioList-closure-01.json`. Parent closure remains with
the coordinator.

Pinned appearance remains **BLOCKED**: reproducible reference captures from the
pinned implementation, with viewport/font/theme/state metadata, and an executable
raster comparison against the port are prerequisites. Neither is available here;
DOM attributes and computed layout assertions do not establish visual parity.

## RadioList-closure-01 integration repair

The coordinator's check at `97f944a8f69e3ecdc7a5bd9d0f0769cb01cc4027`
reported E0282 in the status matrix closure. Its props tuple now explicitly uses
`(InputStatusType, bool)`, so `has_message.then(...)` has a known receiver type
before macro expansion. Assertions and production behavior are unchanged.
Standalone rustfmt, Node syntax validation, radio sync tests, evidence JSON parsing,
and whitespace checks passed locally. Cargo and Chrome were not run per assignment;
the coordinator must rerun `radio_list_closure` and the declared suites.

## RadioList-closure-05 verification follow-up

Reviewed `AGENTS.md`, both radio port notes, recovery notes and saved Git result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (its own patch only changes the
StackToast verifier). Read the cached pinned RadioList implementation and spec;
Git blob hashes match `929627caeee7921dca6c57e03adb9bd9a42b51c1` and
`3e8c21b2246a669932098036edf71e5f70c49440`. Fetched and read the horizontal
example at `476a3153417dbf75c565f7df05b0784e94ddd59e`; its blob hash is
`303ba9bd3dc897ffff5efdaa6ed13353aa0f5554`. Assigned behavior already exists;
production, showcase and styles are unchanged.

- **05:** `radio_list_closure` adds
  `explicit_and_generated_names_group_every_radio_without_cross_group_collisions`:
  explicit name on both options, shared nonblank omitted names, distinct names
  across groups, native radio type, no custom tabindex and controlled checkedness.
  Browser `radio_list` now compares exact native FormData entries for the explicit
  name, and checks horizontal/default groups have distinct generated names.
- **06:** Existing SSR and browser suites cover group-only reason gating,
  individually disabled inputs, focusable aria-disabled radios, tooltip/AX reason,
  blocked pointer/keyboard selection and disabled form omission. Added a browser
  assertion that enabling the group leaves its individually disabled item disabled.
- **07:** Existing SSR tests cover Field/control style destinations and ignored
  container props in InputGroup/horizontal-label layouts. Existing browser tests
  exercise native arrow selection/focus, AX radio semantics and computed >=3:1
  circle edge/fill contrast at rest, hover and press for both selection states in
  all three shipped themes and both schemes. This is computed-color testing, not
  visual parity or spoken-output evidence.
- **08:** Extended browser assertions compare exact pinned horizontal content,
  initial Medium selection, row/20px layout, aligned row tops and actual 20px
  inter-row gaps, shared native names, and one controlled checked choice after
  selecting Small, Large and Medium. These assertions do not compare pixels.

Passed locally: `node --check tests/radio_list.browser.mjs`,
`node tests/radio_list_sync.mjs`, standalone rustfmt on the changed Rust test,
evidence JSON parsing, and `git diff --check`. No Cargo, Chrome, background
service, manual device check or spoken-output check was run. Coordinator must
execute Rust `radio_list`, `radio_list_closure` and browser `radio_list`, plus
shared checks. Evidence: `docs/closure-evidence/RadioList-closure-05.json`.
Parent closure remains coordinator-owned.

Pinned horizontal appearance remains **BLOCKED**: reproducible pinned upstream
reference captures with viewport/font/theme/state metadata and an executable
raster-output comparison are missing. Neither content nor geometry assertions
substitute for that comparison.

## RadioList-closure-09 verification follow-up

Reviewed `AGENTS.md`, both radio port notes, recovery notes and saved Git tree
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (its patch only repairs the
StackToast verifier). Fetched, read and Git-blob-hash-verified upstream
`RadioList.tsx` and all four assigned CLI templates at
`476a3153417dbf75c565f7df05b0784e94ddd59e`:

- PricingTier: `68b6ae9b6c7eed46cf2a28483a82382008c23c3f`.
- Showcase: `90eb68a3c115596ab9b533528a452c32098dd5e4`.
- WithDescriptions: `f323f81893e2af405198c7c9b8ef9afa8943c2dc`.
- WithValidation: `a09acdc80debc3002351c7e266eb0e46e6a41b56`.

The current implementation already matches the assigned behavior; production,
showcase and styles are unchanged. Extended existing executable browser suite
`radio_list` with scoped exact label/value/helper/end-content comparisons for
**09–11**, initial empty selection and nonblank shared names distinct between
templates. Each enabled choice must yield exactly one native checked radio and
one controlled selected row. **12** adds native `required`, `valueMissing` and
`checkValidity()` assertions on every radio before and after selection, retaining
required while clearing invalidity and removing the rendered error message.
Existing group/item AX description assertions remain in that suite. These are
content/behavior assertions, not pixel comparisons.

Local checks: Node syntax validation, `node tests/radio_list_sync.mjs`, evidence
JSON parsing and `git diff --check`. Cargo, Chrome and background services were
not run per assignment. Coordinator must execute Rust `radio_list` and
`radio_list_closure` and browser `radio_list` plus shared checks. No manual device
or spoken-output check is claimed. Evidence:
`docs/closure-evidence/RadioList-closure-09.json`. Parent closure is coordinator-owned.

Pinned appearance remains **BLOCKED**: reproducible captures of the pinned
upstream templates with viewport/font/theme/state metadata, and an executable
raster-output comparison against the port, are exact prerequisites. Neither is
available here; DOM/content assertions do not close visual parity.

## Blocked

- **02 (compile-time requirement):** Making `value` and `on_change` mandatory would break the published caller-owned-radio mode and needs approval. All five named examples pass both props. The checklist stays open.
