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

## Blocked

- **02 (compile-time requirement):** Making `value` and `on_change` mandatory would break the published caller-owned-radio mode and needs approval. All five named examples pass both props. The checklist stays open.
