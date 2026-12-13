# useThemeName

Pinned upstream: [`theme/useTheme.ts`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/theme/useTheme.ts), [`useThemeName.doc.mjs`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/theme/useThemeName.doc.mjs), and [`useThemeNameHookUsage`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Theme/useThemeNameHookUsage.tsx).

- **Implemented (:01–03):** The existing parameterless `ThemeName::use_theme_name()` now falls back to `<html data-astryx-theme>` when there is no provider. With no provider, SSR and the initial render before the browser effect return `None`; after mount, root changes are delivered by a shared observer, released by the last subscriber. A missing attribute yields `None`, distinct from the literal name `default`. `data-theme` controls scheme, not identity. The **Semantic icon selection** example picks an icon for the same “Saved” status using only the name.
- **Verification-only (:01, :03):** The nearest provider already supplied its active name without resolving mode or tokens. The existing Harbor **useThemeName — Active theme** showcase reuses that path, with card sizing and body text aligned to the pinned example. Use [`ThemeName::use_theme()`](use-theme-port.md) when the caller also needs resolved light/dark mode or token values; its unscoped name fallback is `default`.
- **Blocked / outside scope:** None for the three assigned items. `Theme` still scopes a subtree and does not publish its name to `<html>`; the root fallback reads an attribute supplied by the host. Changing provider-to-root synchronization or extending the token hook is separate work.

## Verification still open

- `cargo test --locked --test use_theme_name --test theme`: no-context SSR, a literal `default` provider, nearest-provider selection, and existing mode/token regressions.
- `node tests/use_theme_name.browser.mjs` with the showcase and CDP available: a name set before mount, live changes and removal, precedence over the root, mode not substituting for identity, and the semantic icon changing without changing the “Saved” status. `tests/theme.browser.mjs` still covers the original Harbor example and theme scopes.
- Manually compare the Harbor card with the pinned template in light and dark. Check that the two Saved glyphs read as the same status and are decorative; there are no visual states of the hook itself.

The coordinator runs the Rust and browser suites; neither was run in this assignment.
