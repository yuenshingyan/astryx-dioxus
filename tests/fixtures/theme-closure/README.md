# Pinned Theme source references

These are unmodified sources downloaded from
`https://raw.githubusercontent.com/meta/astryx/476a3153417dbf75c565f7df05b0784e94ddd59e/`.

- `Theme.tsx`, `Theme.doc.mjs`, `defineTheme.ts`: `packages/core/src/theme/`
- `ThemeApply.{tsx,doc.mjs}`, `ThemeNested.{tsx,doc.mjs}`,
  `ThemeShowcase.{tsx,doc.mjs}`, `ThemeSwitcher.{tsx,doc.mjs}`,
  `useThemeHookUsage.{tsx,doc.mjs}`, `useThemeNameHookUsage.{tsx,doc.mjs}`:
  `packages/cli/assets/templates/blocks/components/Theme/`

Retain the upstream copyright notices. See `THIRD_PARTY_NOTICES.md`.
Reproduce downloads by appending each original path to the pinned raw URL.
These are source references, **not reference screenshots**.

The templates use Section/Stack/Heading/Text composition absent from the current
simplified showcase. Upstream Distinct deliberately changes only its Warm/Forest
heading labels; its remaining shared content and action props are identical.
The behavioral tests compare those shared children, not the differing headings.

No rendered upstream captures were available for this assignment, and the worker
was instructed not to start Chrome or a service. Pinned visual comparison remains
blocked pending reproducible captures of Apply, Nested and Distinct in both
schemes (with renderer/version, viewport, DPR, fonts and capture recipe) and an
executable image comparison against port output under the same conditions.
