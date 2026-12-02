# useThemeName

Pinned upstream: [`theme/useTheme.ts`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/theme/useTheme.ts), [`useThemeName.doc.mjs`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/core/src/theme/useThemeName.doc.mjs), and [`useThemeNameHookUsage`](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/packages/cli/assets/templates/blocks/components/Theme/useThemeNameHookUsage.tsx).

## Behavior

`ThemeName::use_theme_name()` takes no arguments and reads only the nearest provider's name. Without a provider it follows `<html data-astryx-theme>` after mount; SSR and a missing root attribute yield `None`, not the literal name `default`. `data-theme` is a mode attribute, not an identity fallback. The root fallback reads a host-supplied attribute; `Theme` does not publish its subtree's name to `<html>`.

Use the name hook for identity-only decisions, such as the showcase's **Semantic icon selection**, which chooses a decorative icon without changing the “Saved” label. Use [`ThemeName::use_theme()`](use-theme-port.md) when the caller also needs resolved light/dark mode or token values; its unscoped name fallback is `default`.

## Closure verification

The saved implementation (`b9e0aad6`, recorded in the queue snapshot at `f8e2af30`) already provides this behavior. `useThemeName-closure-01` changes tests and evidence only:

- `cargo test --locked --test use_theme_name`: distinguishes `None` from `Some(default)`, verifies the nearest of two providers, and compares the same identity across forced light and dark while `use_theme()` returns different modes and accent values.
- `node tests/use_theme_name.browser.mjs` with the showcase and CDP available: asserts root identity before and after mutations, provider precedence, and absence with a root mode still present. Checks the Saved SVG markup switches and restores with identity, while the label and `aria-hidden` stay the same.

These are behavioral checks, not appearance comparisons. The hook renders nothing; the Harbor card's pinned appearance belongs to the separate Theme showcase review. The coordinator runs both declared suites; neither was run in this assignment.
