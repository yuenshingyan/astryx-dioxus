# FieldStatus checkpoint

`FieldStatus` renders a visible validation message. The attached box overlaps the control without intercepting pointer input; the detached box has a decorative status glyph. The control still owns `aria-invalid` and any description association. Custom variants and the deprecated `tooltip` identifier render a plain box, not a tooltip.

The FieldStatus-owned announcement hook writes on mount and message or severity changes, skipping empty messages. It uses the shared persistent writer: errors use its assertive channel, and warnings and successes use its polite channel. Under FieldStatus AR1 and [AST-086 FR4](https://github.com/meta/astryx/blob/476a3153417dbf75c565f7df05b0784e94ddd59e/docs/specs/AST-086-status-announcements/spec.md), an enclosing live region owns the visible message instead. FieldStatus checks that ownership both when queuing and before writing so it does not send a duplicate to the shared channel. The visible box does not acquire a live-region role. Native-dialog routing uses the existing fallback; the upstream modal announcement provider is not ported.

## Implemented in the showcase (04–06)

The pinned `FieldStatus.doc.mjs` places repeat-submit handling in the form, not in `FieldStatus`. The validation example compares the ordered current errors with the last submitted errors. The first failure mounts the field descriptions and makes no form announcement. An identical failed submit leaves the descriptions mounted, sends one count-and-first-error summary via `use_announce`, and moves focus to the first invalid input. A changed error set updates the descriptions without a repeat-submit summary.

`FieldStatusBasic` (**FieldStatus — Basic**) preserves the pinned pair of detached error/success messages and explains their use below checkboxes, switches, and custom controls. `FieldStatusShowcase` (**FieldStatus**) preserves the pinned detached error/warning/success stack and extends it with a control that cycles through attached feedback, as described by the upstream showcase metadata. The attached showcase control is demo-only.

## Verification only (01–03)

Compared the existing component, announcement hook, and catalog examples with Meta Astryx `476a3153417dbf75c565f7df05b0784e94ddd59e`. The required severity and message props, optional description ID, default attached and explicit detached variants, and persistent live-region behavior were already implemented. No production component or CSS changes were needed.

The existing SSR test covers attributes and decorative glyphs; the Node bridge test covers urgency routing, empty and withdrawn messages, and enclosing live-region ownership. The expanded browser test covers both example titles, actual overlap, the decorative glyph, conditional mounts, type and message updates, enclosing log ownership, first vs. repeated submits, focus transfer to the first remaining invalid input, and forced colors. Rust and browser verification are for the coordinator. DOM writes cannot verify spoken output; manually check first/repeated submit speech and focus order in a screen reader, and compare both catalog presentations visually against upstream. Entry animation is not part of this assignment.

## Blocked parity outside assigned paths

The pinned doc illustrates an **assertive** form summary, but the port's public `use_announce` only sends polite action announcements. The demo uses the existing polite API. Adding an urgency-aware public hook without breaking existing callers would require `src/hooks/use_announce/mod.rs`, `src/hooks/use_announce/announce_transition.js`, and `src/lib.rs`. Field errors still use the existing assertive channel.

```sh
node --test tests/field_status_announcement.mjs
SHOWCASE_URL=http://127.0.0.1:8129 node tests/field_status.browser.mjs
```
