# DropdownMenuGroup checkpoint

Source reviewed at Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`: `DropdownMenuGroup.tsx`, its English docs and spec, `renderDropdownItems.tsx`, the group cases in `DropdownMenu.test.tsx`, and both `DropdownMenuGroup/` catalog templates.

## Implemented

- **05** — Replaced the inline native-button preview with `DropdownMenuGroupShowcase`: a Version menu with the two named compound groups, real menu rows, and demo toasts on activation.

## Verification-only

- **01–03** — The group already has no finite variants. Its visible, noninteractive title supplies `aria-labelledby`; omitting it leaves the group unnamed unless the caller names it. Action, checkbox, radio-group, and submenu children pass through. The menu controller already traverses rows rather than headings for arrow navigation and typeahead. Put interactive controls in the menu's header or footer, not in the title.
- **04** — Data `Section` already uses the same heading target and styles as the compound group. The Rust data renderer reuses the compound group's `aria-labelledby`; upstream data sections instead use `aria-label` with a hidden-from-AT visual heading. Compound host props reach the group root; pass `dioxus::events::onmounted(handler)` through `attributes` to access the element (the Dioxus counterpart to a ref).
- **06** — Retained `DropdownMenuGroupWithSelectable`: the existing Run settings menu uses compound radio and checkbox rows under Model and On completion. The data API has no selectable row type.

The focused SSR tests cover naming, root props, row order, and supported compound child types. The browser test covers real keyboard focus across group boundaries, heading exclusion from typeahead, action feedback, mounted root access, computed heading parity between data and compound groups, and group names in the Chromium accessibility tree. The existing radio-group browser test also exercises selection in the selectable example.

## Closure-01 follow-up

Reviewed the pinned group implementation, spec, English documentation, and data
renderer again at `476a3153417dbf75c565f7df05b0784e94ddd59e`. The supplied saved tip
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` changes only Stack Toast queue verification,
not DropdownMenuGroup. `docs/queue-recovery.md` has no group-specific recovery entry.
No production changes were needed for requirements 01–04.

Extended `dropdown_menu_group` SSR coverage with
`untitled_group_preserves_a_caller_supplied_label` and
`data_sections_share_compound_heading_markup_and_unnamed_behavior`: these assert
caller naming, matching data/compound heading markup and title-before-row order,
heading-ID labelling, and unnamed title-less sections. Extended
`dropdown_menu_group.browser` to assert no focusable title descendants or explicit
tabindex, that the mounted element is the group root, and equivalent data-section
heading semantics. Existing tests cover all four compound child types, host props,
visible titles, accessibility-tree names, and arrow/typeahead exclusion.

Local checks: direct rustfmt on the changed Rust test, `node --check` on the browser
suite, and `git diff --check`. Cargo and browser execution are deliberately deferred
to the coordinator. Computed style equality between the two Rust rendering paths
is not pinned visual parity. Pinned appearance remains BLOCKED pending reproducible
upstream reference captures (with viewport/theme/font settings) and an executable
pixel comparison against the Rust output. No device or spoken-output checks claimed.

## Closure-05 follow-up

Re-fetched `DropdownMenuGroup.tsx`, `renderDropdownItems.tsx`, and both named
catalog templates from the pinned commit
`476a3153417dbf75c565f7df05b0784e94ddd59e`. The template and group files match the
previously reviewed local sources byte-for-byte. Reviewed saved result
`f8e2af3084dc5cf820d73b6f300644979d4c2bbb` (Stack Toast verifier changes only)
and `docs/queue-recovery.md` (no group recovery). Requirements 05–06 already
exist; no production or showcase changes were necessary.

Extended `dropdown_menu_group.browser` with an exact comparison of the Version
menu's group/separator/group children and four row labels, End/Home focus
assertions, and last-to-first wrapping that skips both headings and the divider.
Existing assertions check heading names in the accessibility tree, cross-group
arrows, heading exclusion from typeahead, and the As a link demo feedback.
The existing `dropdown_menu_radio_group.browser` already compares the entire
Run settings structure, initial radio/checkbox states, keyboard selection and
independent toggles, keep-open behavior, and persistence across reopening.
The data renderer and `DropdownMenuOption` have no selectable row alternatives;
these titled selectable rows are compound-only, as documented upstream.

Evidence and executable suite declarations are in
`docs/closure-evidence/DropdownMenuGroup-closure-05.json`.
Local checks: `node --check` for both declared browser suites, JSON parsing, and
`git diff --check`. Cargo and browser execution were not run, as instructed;
coordinator execution remains required. No manual device or spoken-output checks
are claimed. Pinned appearance remains BLOCKED: supply reproducible upstream
captures for both templates, including viewport/theme/font/open-state metadata,
and an executable pixel comparison with Rust output. Existing DOM and computed
style assertions do not satisfy that comparison.

## Pending and blocked

No implementation blockers. Browser and Rust tests are pending coordinator runs; manual screen-reader announcements and screenshot comparison with the upstream catalog remain open. The checklist remains open.

```sh
cargo test --locked --test dropdown_menu_group
SHOWCASE_URL=http://127.0.0.1:8144 node tests/dropdown_menu_group.browser.mjs
```
