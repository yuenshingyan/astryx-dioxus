# useAppShellMobile closure follow-up (:05–06)

Reviewed `AGENTS.md`, `docs/app-shell-port.md`, `docs/queue-recovery.md`, and saved
commit `f8e2af3084dc5cf820d73b6f300644979d4c2bbb`. That commit changes only the
Stack Toast verification target/tests; it contains no hook implementation to
recover. The recovery notes contain no saved useAppShellMobile contribution.

## Pinned reference

Inspected the following at Meta Astryx
`476a3153417dbf75c565f7df05b0784e94ddd59e` (GitHub raw source, not a live service
used by the tests):

- `packages/core/src/AppShell/AppShellMobileContext.tsx`
- `packages/core/src/AppShell/useAppShellMobile.doc.mjs`
- `packages/cli/assets/templates/blocks/components/AppShell/AppShellMobileHookUsage.tsx`
- `packages/cli/assets/templates/blocks/components/AppShell/AppShellMobileHookUsage.doc.mjs`

The context returns false mobile/open/enabled flags and an absent drawer ID
outside a provider. Its three callbacks are no-ops. The existing Rust hook in
`src/app_shell/app_shell_mobile_context.rs` already returns safe defaults through
`try_consume_context`; its currently exposed toggle callback is optional, with
`None` representing the unavailable/no-op operation. Callers use
`if let Some(toggle) = state.toggle_mobile_nav { toggle.call(()); }`.
This verification does not claim the Rust state has the upstream open/close or
`hasAutoToggle` members; those API requirements are outside this assignment.
No production code was changed.

Prefer `MobileNavToggle` for the standard hamburger; reserve the hook for custom
shell-adjacent controls. For unrelated responsive state, use `use_media_query`
(`useMediaQuery` upstream), including arbitrary CSS queries and user preferences,
not the AppShell mobile hint. The shell already renders `MobileNavToggle`.

## Focused evidence (:05)

`tests/use_app_shell_mobile_closure.rs` adds:

- `outside_provider_defaults_and_optional_toggle_are_safe`: reads each currently
  exposed default, executes the optional-callback idiom three times, verifies
  state remains unchanged, renders successfully, and checks no button or
  `aria-controls` is emitted by the standard toggle outside a provider.
- `sibling_provider_does_not_leak_mobile_state_into_outside_consumer`: verifies a
  mobile/open sibling supplies exactly one toggle with its own drawer ID and
  expanded state while the outside consumer still observes defaults.
- `standard_shell_trigger_is_mobile_nav_toggle_linked_to_managed_drawer`: checks
  the standard toggle test ID occurs once, its collapsed disclosure state, and
  equality between `aria-controls` and the managed dialog's ID.
- `unrelated_media_query_does_not_inherit_shell_mobile_hint`: evaluates a motion
  preference through `use_media_query` inside an explicitly mobile provider and
  asserts its independent SSR false default.

Existing executable suites `app_shell.browser` and `use_media_query.browser`
cover live standard-toggle opening/Escape/restoration and independent native
width/color/motion query updates, respectively. They were inspected, not run.
These are behavior assertions, not visual-parity evidence. No appearance changes
or pinned appearance claims are part of this assignment.

## Reference conflict (:06)

The hook API doc has no named inline examples or template metadata fields.
However, the pin **does** contain associated template metadata:
`AppShellMobileHookUsage.doc.mjs` sets `exampleFor: 'useAppShellMobile'` and
`name: 'useAppShellMobile — Custom Mobile Trigger'`. Its implementation consumes
the surrounding shell. The existing AppShell showcase owns a custom-trigger
arrangement; this assignment adds no duplicate hook showcase or metadata.

Thus the literal requirement “No own named inline examples or associated template
metadata” cannot be verified as a statement about the pinned source. Closing :06
requires coordinator clarification/approval to interpret it as “no inline examples
in the hook API doc; retain the separately owned AppShell template”, or a corrected
requirement. No checklist or parent closure was changed.

## Integration repair

The coordinator's check at `78595e7ccc153d8cc94ed77b233d0edcddf01ec3`
passed all eight `app_shell`, four `use_app_shell_mobile_closure`, and two
`use_media_query` Rust tests. The browser reached the custom trigger's desktop
transition, then timed out waiting for `button:disabled`. This selector conflicts
with the existing Button contract: disabled controls remain focusable and expose
`aria-disabled="true"` instead of native `disabled`.

`app_shell.browser` now waits for that accessible disabled state and no dialog.
It also asserts the unavailable trigger drops `aria-controls` and `aria-expanded`,
then clicks it and asserts the drawer remains absent and the trigger remains
ARIA-disabled. No production code changed. Ran `node --check` on the repaired
suite and `git diff --check`; runtime browser verification remains with the
coordinator. This repair does not resolve the :06 reference conflict above.

## Verification

Ran standalone rustfmt on the added test and `git diff --check`. Cargo and browser
execution (including all shared suites) are intentionally deferred to the
coordinator. No Chrome, server, manual device, spoken-output, or visual comparison
was run.
