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

## Closure-01 follow-up (requirements 01–04)

Reviewed the saved tree at `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`,
`docs/queue-recovery.md`, and the saved touch changes in `9ffb263` before
adding coverage. Production code and CSS remain unchanged.

Re-read the pinned upstream group runtime, API doc and spec. Their Git blob
hashes match the tree manifest for `476a3153417dbf75c565f7df05b0784e94ddd59e`:

- `ToggleButtonGroup.tsx`: `d28b172725a95cb0c8225b9d10bdd79cc9997e0e`
- `ToggleButtonGroup.doc.mjs`: `608122902517d939dda2b8492a14cbe87ded730f`
- `ToggleButtonGroup.spec.md`: `5db6d4fd1bf2eb3d93994aa24cb76232e2caf67c`

The Rust API expresses the upstream single/multiple discriminated union as the
required `ToggleButtonGroupSelection` enum, not a separate defaulted `type`
prop. `Single` carries `Option<String>` and its callback; `Multiple` carries
`Vec<String>` and its callback. Neither variant has an uncontrolled/defaultValue
API. This is the existing typed adapter, not a new public API change.

New `toggle_button_group_closure` SSR tests assert four empty/unmatched
controlled values leave every valued member unpressed despite contradictory
member props, and that only value-bearing members use multiple selection.
Existing `toggle_button_group` SSR tests cover horizontal/medium/enabled
defaults, vertical/small/large overrides, disabled inheritance, label ownership,
blank-label errors and layer boundaries.

The new `ControlledRequests` showcase fixture and
`toggle_button_group_closure` browser suite assert exact single `None`/`list`
requests and ordered multiple append/remove payloads. Before applying each
request, the suite asserts the old pressed state remains; after explicit caller
application, it asserts the new state. It also asserts zero member callback/Action
events, no member `aria-busy`, and disabled-member inertia. Existing
`toggle_button_group` and `toggle_button` browser suites remain declared for
keyboard activation, deselection, size overrides, disabled inheritance, AX group
name and Action isolation.

Local checks: standalone rustfmt, `node --check` for both group browser suites,
and `git diff --check` passed. Rust tests, Cargo checks and browser execution
were deliberately not run; the coordinator must execute the declared suites
against a rebuilt showcase. No device or spoken-output checks were performed.

**BLOCKED — 04:** the shared router's `groupOwner` in
`src/hooks/use_press_feedback/press_feedback.js` accepts only ButtonGroup, and
`src/hooks/use_group_press_tracking.js` is absent. Both paths are outside this
assignment's allowlist. Prerequisite: coordinator integration of the saved shared
router and tracking bridge from `9ffb263` (after review), or explicit permission
to modify those upstream-owned hook files. Then run real touch slide/release,
cancel and measured 44px/half-gap target tests, including disabled neighbors;
no DOM-only proxy or partial tracking wiring was added here.

**BLOCKED — pinned appearance:** reproducible pinned ToggleButtonGroup reference
captures were not recovered. Provide captures with viewport, DPR, theme, font
and interaction-state metadata (or a runnable pinned reference with an approved
capture procedure), then add and run an actual output/raster comparison. Existing
DOM/layout checks are not evidence of visual parity. Parent closure remains
with the coordinator.

## Integration compile repair

The coordinator's WASM showcase check reported E0277 in `ControlledRequests`:
its member Action probe inferred `Pin<Box<anonymous async future>>` instead of
`Pin<Box<dyn Future<Output = ()>>>`. The probe now declares the required return
type explicitly, preserving its event counter and ready future. Component code,
public APIs and assertions are unchanged. Standalone rustfmt and
`git diff --check` passed; Cargo and browser execution remain coordinator-owned.

## Prior blockers (still open)

- **04 — Touch slide and measured targets:** the active worktree has Button's individual press behavior but no shared tracking for ToggleButtonGroup. Saved commit `9ffb263` includes a router integration in `src/hooks/use_press_feedback/press_feedback.js` and a bridge in `src/hooks/use_group_press_tracking.js`, both outside the assigned paths. The saved CSS also lives in the unassigned `assets/styles/components/button-states-group-icon.css`; the coordinator can instead place the rules in the assigned group stylesheet before regenerating `assets/astryx.css`. No partial touch wiring was applied. Once integrated, check release over a different member, release outside, pointer cancellation, one activation per release, and finger growth toward 44px capped by half the gap (including next to disabled controls), with no visual growth.
