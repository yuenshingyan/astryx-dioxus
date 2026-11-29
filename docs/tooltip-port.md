# Tooltip checklist follow-up

Source pin: Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`; `Tooltip.tsx` (`02158c36794e99c9eb973cd427df8628b72c571e`), `useTooltip.tsx` (`bed87b68b5542c1f7e1177d8bc544b22ad2ee16d`), family docs, spec, interaction tests, and the four catalog `.doc.mjs`/`.tsx` pairs. Existing inline Tooltip and private Button, StatusDot, and truncation bridges were reviewed before the follow-up. The private bridges remain in place.

## Implementation

- **01 — Placement/alignment:** shared `LayerPlacement` and `PopoverAlignment`, defaulting to `Above` and `Center`. The popover uses its direction and CSS `self-*` anchor areas; engines without native anchor positioning use the shared viewport-clamped Tooltip fallback.
- **02–03 — Focus/touch:** keyboard-visible focus checks the anchor and its focusability for auto, any descendant for always, and neither for never. Touch/pen goes through the completed-tap recognizer, not hover or focus. Auto lets an enabled native/semantic control own its action and allows an `aria-disabled` control to reveal its reason. Tap forces reveal; none never reveals by tapping. For pinned information help, use InfoTip.
- **04 — Enablement/indication:** enabled by default; disabling cancels pending implicit triggers and closes an uncontrolled preview. `has_hover_indication: None` means text-only auto; `Some(true)` and `Some(false)` force the cue on or off for enabled help. The existing `Tooltip`/`TooltipProps` plain-text input and boolean cue keep their signatures.
- **05 — Visibility:** initial uncontrolled open is read once, while `is_open` owns controlled visibility. Focus can request `true` while held closed; Escape can request `false` while held open. Neither request commits controlled visibility. Actual visibility changes also report through `on_open_change`, as in the pinned Tooltip tests.
- **06 — Delays/ownership/content:** 200 ms hover delay and 0 ms hide delay (the pinned source adds a 100 ms pointer bridge for a hoverable surface at zero). Wrapped children preserve the first element's DOM/native semantics. The external-anchor equivalent to React `anchorRef` binds a caller-owned DOM ID as a sibling and preserves caller description IDs. Supply short, noninteractive phrasing `Element` content so the surface can also appear in inline text. Use HoverCard or Popover for links and actions.
- **07–10 — Examples:** `TooltipShowcase`, `TooltipActionBarTooltips`, `TooltipHookUsage`, and `TooltipInlineTextTooltips` in `examples/showcase/tooltip.rs`. The hook example keeps the trigger separate from its rendered tooltip and adds Show/Hide commands to the upstream direct-hook example. The showcase also illustrates controlled requests, RTL placement, and disabled/reveal-only/hover-only triggers.

## Verification only (pending integration)

- Local checks: targeted rustfmt, `git diff --check`, JavaScript syntax checks, and an isolated Node smoke test with mocked DOM for controlled focus/Escape/commit, disabled tap and teardown. The mock does not verify browser or assistive-technology behavior.
- `tests/tooltip.rs` and `tests/tooltip_inline.rs` cover rendered defaults, rich content, wrapper and external ownership, native attributes, and inline descriptions/cues. `tests/tooltip.browser.mjs` exercises controlled focus and Escape, RTL geometry, hook commands, and touch classification; `tests/tooltip_inline.browser.mjs` covers inline keyboard and pointer interaction. Run these, the shared Tooltip/truncation suites (including Safari), and the existing Rust checks after regenerating CSS.
- Visual comparison, live AT announcements, the full four-by-three geometry grid across engines, timing and hover-bridge measurements, and lifecycle checks on reparent/remove remain unverified. Do not close checklist entries on the basis of this source comparison alone.

## Outside this assignment

- `src/lib.rs` (and the facade in `src/tooltip/mod.rs`) is needed for conventional crate-root re-exports of `TooltipWithOptions`, `TooltipWithOptionsProps`, `TooltipAnchor`, `TooltipOptions`, the trigger-policy enums, `TooltipHandle`, and the free `use_tooltip` hook. The existing `TooltipProps` export provides the configurable render functions and hook without changing the inline API in this assignment.
- `assets/astryx.css` needs coordinator regeneration from `assets/styles/components/item-list-toolbar-chat.css`. No generated assets or checklist entries were changed here.
