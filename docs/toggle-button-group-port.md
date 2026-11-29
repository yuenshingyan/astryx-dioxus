# ToggleButtonGroup checkpoint

Compared with Meta Astryx at `476a3153417dbf75c565f7df05b0784e94ddd59e`: the group and member implementations in `packages/core/src/ToggleButton/`, `ToggleButtonGroup.doc.mjs`, the shared `hooks/useGroupPressTracking.ts`, and the three named CLI templates. The checklist stays open.

## Implemented in this follow-up

- **03 — Accessible name:** the group already required a label prop and owned its name and role. It now rejects a blank or whitespace-only label with a recoverable render error, like ButtonGroup.
- **05–06 — Named showcases:** “Toggle Button Group” and “ToggleButtonGroup — Vertical” share the pinned List/Grid/Board and Active/Pending/Closed arrangements, starting with Grid and Active. Each arrangement holds independent single and multiple selections. The existing size and disabled demonstrations remain. The named arrangements were recovered from saved work `9ffb263` rather than reimplemented.

## Verification-only

- **01 — Controlled modes:** `ToggleButtonGroupSelection` already models the controlled single and multiple modes, with `None` for empty single selection and no `defaultValue` API. Activating the selected single value requests `None`.
- **02 — Defaults and overrides:** horizontal, medium, and enabled defaults already exist. Vertical stacks; small and large sizes are available; an explicit member size takes precedence and either the group or member can disable the member.
- **03 — Member ownership:** a value-bearing toggle uses the nearest group's controlled state and change callback, not its own pressed state, pressed-change callback, or async action. A native `onclick` still runs first, as in the pinned component; it is distinct from the pressed-change callback. A toggle without a value keeps its own pressed state; layer boundaries clear group inheritance.
- **07 — Related family example:** “ToggleButton — Group” already exists in `examples/showcase/toggle_button.rs`, with the horizontal icon-only view switcher (List selected) and independent formatting toggles (Bold selected). The artwork is a local SVG adaptation.

The prior checkpoint recorded SSR naming and layer isolation and Chrome single deselection, multiple selection, keyboard focus retention, size override, disabled inheritance, and accessible name. This follow-up adds SSR cases for defaults, overrides, and blank labels, plus browser assertions for the named examples. Rust tests, browser checks, generated CSS, visual comparison, and manual assistive-technology checks were not run in this queue.

## Blocked

- **04 — Touch slide and measured targets:** the active worktree has Button's individual press behavior but no shared tracking for ToggleButtonGroup. Saved commit `9ffb263` includes a router integration in `src/hooks/use_press_feedback/press_feedback.js` and a bridge in `src/hooks/use_group_press_tracking.js`, both outside the assigned paths. The saved CSS also lives in the unassigned `assets/styles/components/button-states-group-icon.css`; the coordinator can instead place the rules in the assigned group stylesheet before regenerating `assets/astryx.css`. No partial touch wiring was applied. Once integrated, check release over a different member, release outside, pointer cancellation, one activation per release, and finger growth toward 44px capped by half the gap (including next to disabled controls), with no visual growth.
